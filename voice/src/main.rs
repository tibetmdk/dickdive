//! Turns speech into text on this computer. Nothing that is said leaves it.
//!
//! A program of its own, started by the assistant when somebody wants to speak:
//! the recogniser brings large libraries and takes over a gigabyte of graphics
//! memory, all of which is given back when this ends.
//!
//! It reads commands, one per line, and answers with events as lines of JSON.

mod endpoint;
mod event;
mod microphone;
mod recogniser;
mod session;

use std::io::BufRead;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use anyhow::{Context, Result};

use event::{Command, Event};
use session::Models;

/// Samples a second, as the recogniser expects them.
const RATE: usize = 16_000;

/// Stays ready for this long after it was last used.
const KEPT_FOR: Duration = Duration::from_secs(180);

fn main() -> Result<()> {
    let mut paths = std::env::args_os().skip(1).map(PathBuf::from);
    let usage = "usage: dickdive-voice <speech model> <detector model>";
    let speech = paths.next().context(usage)?;
    let detector = paths.next().context(usage)?;
    let mut models = Models::new(speech, detector);

    let commands = read_commands();
    while let Ok(command) = commands.recv_timeout(KEPT_FOR) {
        // The others only mean something while listening.
        if command == Command::Listen {
            session::run(&mut models, &commands)
                .unwrap_or_else(|error| Event::Failed(format!("{error:#}")))
                .send();
        }
    }
    Ok(())
}

/// Ends the channel, and with it the program, when the assistant is gone.
fn read_commands() -> Receiver<Command> {
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let Some(command) = Command::parse(&line) else {
                continue;
            };
            if sender.send(command).is_err() {
                break;
            }
        }
    });
    receiver
}
