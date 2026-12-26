//! Listens to the person through a helper program, which runs only while it is
//! needed. See `voice/`.

use std::process::Stdio;
use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::{Mutex, OwnedMutexGuard, mpsc};

use crate::settings;

/// The last three end the listening.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Heard {
    /// How loud it is right now, from 0 to 1.
    Level(f64),
    /// The words so far. They may still change.
    Partial(String),
    /// The whole sentence.
    Final(String),
    /// Nobody spoke.
    Nothing,
    Failed(String),
}

#[derive(Clone, Default)]
pub struct Voice {
    helper: Arc<Mutex<Option<Helper>>>,
}

struct Helper {
    commands: mpsc::UnboundedSender<&'static str>,
    events: Lines<BufReader<ChildStdout>>,
    /// Ends the program when the assistant ends.
    process: Child,
}

/// A running recording. Dropping it early stops the microphone.
pub struct Listening {
    helper: OwnedMutexGuard<Option<Helper>>,
    is_over: bool,
}

/// Takes what has been said so far as everything.
pub struct Finish(mpsc::UnboundedSender<&'static str>);

impl Voice {
    pub async fn listen(&self) -> Result<Listening> {
        let mut helper = self.helper.clone().lock_owned().await;
        let is_running = matches!(
            helper.as_mut().map(|helper| helper.process.try_wait()),
            Some(Ok(None))
        );
        if !is_running {
            *helper = Some(Helper::start()?);
        }
        let mut listening = Listening {
            helper,
            is_over: false,
        };
        listening.helper()?.commands.send("listen")?;
        Ok(listening)
    }
}

impl Listening {
    pub fn finisher(&mut self) -> Result<Finish> {
        Ok(Finish(self.helper()?.commands.clone()))
    }

    pub async fn next(&mut self) -> Result<Heard> {
        let line = self.helper()?.events.next_line().await?;
        let heard = match line {
            Some(line) => serde_json::from_str(&line)?,
            None => Heard::Failed("ses programı kapandı".to_owned()),
        };
        self.is_over = !matches!(heard, Heard::Level(_) | Heard::Partial(_));
        Ok(heard)
    }

    fn helper(&mut self) -> Result<&mut Helper> {
        self.helper.as_mut().context("ses programı çalışmıyor")
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        if !self.is_over {
            // Events of this recording would be mistaken for the next one's.
            *self.helper = None;
        }
    }
}

impl Finish {
    /// Returns whether there was still something to finish.
    pub fn now(&self) -> bool {
        self.0.send("finish").is_ok()
    }
}

impl Helper {
    fn start() -> Result<Self> {
        let models = settings::voice_models()?;
        for file in [&models.speech, &models.detector] {
            ensure!(
                file.is_file(),
                "dikte kurulu değil. Dock'taki simgeye sağ tıklayıp Kurulum'u seç, oradan ekle"
            );
        }
        let mut process = Command::new(settings::voice_program()?)
            .args([&models.speech, &models.detector])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .context("ses programı başlatılamadı")?;
        let stdin = process.stdin.take().context("ses programına yazılamıyor")?;
        let stdout = process.stdout.take().context("ses programı okunamıyor")?;
        Ok(Self {
            commands: write_lines(stdin),
            events: BufReader::new(stdout).lines(),
            process,
        })
    }
}

fn write_lines(mut stdin: tokio::process::ChildStdin) -> mpsc::UnboundedSender<&'static str> {
    use tokio::io::AsyncWriteExt;

    let (sender, mut lines) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Some(line) = lines.recv().await {
            if stdin
                .write_all(format!("{line}\n").as_bytes())
                .await
                .is_err()
            {
                break;
            }
        }
    });
    sender
}
