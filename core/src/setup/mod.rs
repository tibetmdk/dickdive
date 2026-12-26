//! What has to be in place before the assistant can be used. The window that leads
//! through it is in `setup/`; it asks here how things stand and hands over the keys.

mod keys;
mod status;

use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use clap::Subcommand;

pub use keys::Service;
pub use status::is_needed;

use crate::settings;

#[derive(Subcommand)]
pub enum Part {
    /// Print what is there and what is missing, as JSON
    Status,
    /// Check a key given on standard input and keep it when it works
    Key { service: Service },
}

pub async fn run(part: Option<Part>) -> Result<()> {
    match part {
        None => open(),
        Some(Part::Status) => {
            println!("{}", serde_json::to_string(&status::read().await)?);
            Ok(())
        }
        Some(Part::Key { service }) => {
            let key = std::io::read_to_string(std::io::stdin())?;
            println!(
                "{}",
                serde_json::to_string(&keys::take(service, &key).await)?
            );
            Ok(())
        }
    }
}

/// Opens the window, which goes on by itself.
pub fn open() -> Result<()> {
    let window = settings::setup_window()?;
    ensure!(
        window.is_file(),
        "kurulum penceresi bulunamadı: {}. Kurulum betiğini yeniden çalıştır.",
        window.display()
    );
    Command::new("gjs")
        .arg("-m")
        .arg(window)
        .arg(std::env::current_exe()?)
        // It outlives the terminal it was opened from.
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("gjs çalıştırılamadı")?;
    Ok(())
}
