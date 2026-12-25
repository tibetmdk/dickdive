//! Records from the default microphone through PipeWire.

use std::process::Stdio;

use anyhow::{Context, Result};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::mpsc;

/// Samples a second, as the model expects them.
const RATE: usize = 16_000;

/// How much is read at a time: a twentieth of a second of 16 bit samples.
const CHUNK: usize = RATE / 20 * 2;

/// Loudness that counts as speaking up.
const LOUD: f64 = 0.12;

/// Recording ends when this is dropped. What is said before anybody listens is
/// kept, so that recording can begin while the connection is still being made.
pub struct Microphone {
    _process: Child,
    chunks: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl Microphone {
    pub fn open() -> Result<Self> {
        // Tests speak through a program of their own.
        let mut command = match std::env::var_os("DICKDIVE_LIVE_MICROPHONE") {
            Some(program) => Command::new(program),
            None => {
                let mut command = Command::new("pw-record");
                command.args(["--raw", "--format=s16", "--channels=1", "--latency=20ms"]);
                command.args([&format!("--rate={RATE}"), "-"]);
                command
            }
        };
        let mut process = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .context("mikrofon açılamadı")?;
        let samples = process.stdout.take().context("mikrofon okunamıyor")?;
        let (sender, chunks) = mpsc::unbounded_channel();
        tokio::spawn(record(samples, sender));
        Ok(Self {
            _process: process,
            chunks,
        })
    }

    /// Waits for the next bit of sound. Nothing is lost when the wait is given up.
    pub async fn listen(&mut self) -> Result<Vec<u8>> {
        self.chunks.recv().await.context("mikrofon kapandı")
    }
}

/// Goes on until the recording ends or nobody wants it any more.
async fn record(mut samples: ChildStdout, chunks: mpsc::UnboundedSender<Vec<u8>>) {
    let mut chunk = vec![0; CHUNK];
    while samples.read_exact(&mut chunk).await.is_ok() {
        if chunks.send(chunk.clone()).is_err() {
            return;
        }
    }
}

/// How loud a bit of sound is, from 0 to 1.
pub fn loudness(chunk: &[u8]) -> f64 {
    let (samples, _) = chunk.as_chunks::<2>();
    let sum: f64 = samples
        .iter()
        .map(|sample| (f64::from(i16::from_le_bytes(*sample)) / 32768.0).powi(2))
        .sum();
    let average = (sum / samples.len().max(1) as f64).sqrt();
    (average / LOUD).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_silence_from_speech() {
        assert_eq!(loudness(&[0; 320]), 0.0);
        assert_eq!(loudness(&[0xff, 0x3f].repeat(160)), 1.0);
    }
}
