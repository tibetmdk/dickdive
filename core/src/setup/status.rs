//! Tells what is in place and what is still missing.

use std::collections::HashMap;

use serde::Serialize;
use zbus::OwnedVariant;

use crate::{control, settings};

const EXTENSION: &str = "dickdive@tibetmdk.github.io";
const SHELL: &str = "org.gnome.Shell";

#[derive(Serialize)]
pub struct Status {
    gemini: bool,
    jev: bool,
    /// Brave is installed.
    brave: bool,
    /// Its extension talks to us.
    browser: bool,
    /// What draws the bubble and moves the mouse.
    desktop: Desktop,
    dictation: bool,
    running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Desktop {
    Ready,
    /// The desktop only finds it at the next login.
    Waiting,
    /// Switched off by the person.
    Off,
    /// Made for another version of the desktop, or broken.
    Unfit,
    /// Nobody there to ask.
    Unknown,
}

pub async fn read() -> Status {
    Status {
        gemini: settings::model_key().is_ok(),
        jev: settings::judge_key().is_ok(),
        brave: is_program("brave-browser") || is_program("brave"),
        browser: has_browser_host(),
        desktop: desktop().await,
        dictation: settings::has_dictation(),
        running: control::is_running().await,
    }
}

/// Whether opening the assistant would leave the person with nothing on the screen.
pub async fn is_needed() -> bool {
    // Tests bring their own model and may have no desktop at all.
    if settings::has_stand_in() {
        return false;
    }
    settings::model_key().is_err() || !matches!(desktop().await, Desktop::Ready | Desktop::Unknown)
}

async fn desktop() -> Desktop {
    match ask_shell().await {
        Ok(info) => fitness(info.get("state").and_then(|it| f64::try_from(it).ok())),
        Err(_) => Desktop::Unknown,
    }
}

/// The desktop knows nothing about an extension that came after the login.
fn fitness(state: Option<f64>) -> Desktop {
    match state.map(|it| it as u32) {
        None => Desktop::Waiting,
        Some(1) => Desktop::Ready,
        Some(2 | 6) => Desktop::Off,
        Some(_) => Desktop::Unfit,
    }
}

async fn ask_shell() -> zbus::Result<HashMap<String, OwnedVariant>> {
    let connection = zbus::Connection::session().await?;
    let path = "/org/gnome/Shell";
    let extensions =
        zbus::Proxy::new(&connection, SHELL, path, "org.gnome.Shell.Extensions").await?;
    extensions.call("GetExtensionInfo", &(EXTENSION,)).await
}

fn is_program(name: &str) -> bool {
    let folders = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&folders).any(|folder| folder.join(name).is_file())
}

/// Brave starts this program as soon as its extension is there.
fn has_browser_host() -> bool {
    let ours = std::env::current_exe().unwrap_or_default();
    let ours = ours.as_os_str().as_encoded_bytes();
    let processes = std::fs::read_dir("/proc").into_iter().flatten().flatten();
    processes
        .filter_map(|process| std::fs::read(process.path().join("cmdline")).ok())
        .any(|line| is_browser_host(&line, ours))
}

fn is_browser_host(command_line: &[u8], ours: &[u8]) -> bool {
    let mut words = command_line.split(|byte| *byte == 0);
    words.next() == Some(ours) && words.next() == Some(b"browser-host")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_program_that_brave_starts() {
        let ours = b"/home/a/.local/bin/dickdive";
        for (line, expected) in [
            (&b"/home/a/.local/bin/dickdive\0browser-host\0"[..], true),
            (b"/home/a/.local/bin/dickdive\0run\0", false),
            (b"/home/b/.local/bin/dickdive\0browser-host\0", false),
            (b"", false),
        ] {
            assert_eq!(is_browser_host(line, ours), expected);
        }
    }

    #[test]
    fn a_new_extension_waits_for_the_next_login() {
        assert_eq!(fitness(None), Desktop::Waiting);
        assert_eq!(fitness(Some(1.0)), Desktop::Ready);
        assert_eq!(fitness(Some(2.0)), Desktop::Off);
        assert_eq!(fitness(Some(4.0)), Desktop::Unfit);
    }
}
