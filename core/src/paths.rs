//! Where the assistant keeps its sockets.

use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

use anyhow::{Context, Result};
use tokio::net::UnixListener;

pub fn browser_socket() -> Result<PathBuf> {
    Ok(runtime_dir()?.join("browser.sock"))
}

pub fn control_socket() -> Result<PathBuf> {
    Ok(runtime_dir()?.join("control.sock"))
}

/// A picture to put over the orb.
pub fn orb_cover() -> Result<PathBuf> {
    Ok(runtime_dir()?.join("orb-cover.png"))
}

/// Binds a socket, replacing the file a previous run may have left behind.
pub fn bind(path: PathBuf) -> Result<UnixListener> {
    if std::os::unix::net::UnixStream::connect(&path).is_ok() {
        anyhow::bail!("dickdive is already running");
    }
    let _ = std::fs::remove_file(&path);
    UnixListener::bind(&path).with_context(|| format!("cannot listen on {}", path.display()))
}

fn runtime_dir() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let dir = PathBuf::from(base).join("dickdive");
    DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    Ok(dir)
}
