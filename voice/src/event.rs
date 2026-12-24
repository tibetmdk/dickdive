//! What this program is told and what it answers.

use std::io::Write;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Listen,
    /// Take what has been said so far as everything.
    Finish,
}

impl Command {
    pub fn parse(line: &str) -> Option<Self> {
        match line.trim() {
            "listen" => Some(Self::Listen),
            "finish" => Some(Self::Finish),
            _ => None,
        }
    }
}

/// The last three end the listening.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Event {
    /// How loud it is right now, from 0 to 1.
    Level(f32),
    /// The words so far. They may still change.
    Partial(String),
    /// The whole sentence.
    Final(String),
    /// Nobody spoke.
    Nothing,
    Failed(String),
}

impl Event {
    pub fn send(&self) {
        let line = serde_json::to_string(self).expect("events are plain data");
        let mut output = std::io::stdout().lock();
        // Fails only when the assistant is gone, which ends the program anyway.
        let _ = writeln!(output, "{line}").and_then(|()| output.flush());
    }
}
