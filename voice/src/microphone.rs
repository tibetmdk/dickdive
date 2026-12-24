//! Records from the default microphone through PipeWire.

use std::io::Read;
use std::process::{Child, ChildStdout, Command, Stdio};

use anyhow::{Context, Result};

use crate::RATE;

/// How much is read at a time: a twentieth of a second.
const CHUNK: usize = RATE / 20;

pub struct Microphone {
    process: Child,
    samples: ChildStdout,
}

impl Microphone {
    pub fn open() -> Result<Self> {
        // Tests speak through a program of their own.
        let mut command = match std::env::var_os("DICKDIVE_MICROPHONE") {
            Some(program) => Command::new(program),
            None => {
                let mut command = Command::new("pw-record");
                command.args(["--raw", "--format=f32", "--channels=1", "--latency=20ms"]);
                command.args([&format!("--rate={RATE}"), "-"]);
                command
            }
        };
        let mut process = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("mikrofon açılamadı")?;
        let samples = process.stdout.take().context("mikrofon okunamıyor")?;
        Ok(Self { process, samples })
    }

    /// Waits for the next bit of sound. Returns nothing when recording ended.
    pub fn read(&mut self) -> Option<Vec<f32>> {
        let mut bytes = [0; CHUNK * 4];
        self.samples.read_exact(&mut bytes).ok()?;
        let (samples, _) = bytes.as_chunks();
        Some(samples.iter().copied().map(f32::from_le_bytes).collect())
    }
}

impl Drop for Microphone {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
