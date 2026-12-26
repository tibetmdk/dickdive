//! Lets the command line talk to the running assistant.

use anyhow::{Context, Result};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};

use crate::command::Commander;
use crate::paths;

/// Whether the assistant is there to be asked.
pub async fn is_running() -> bool {
    match paths::control_socket() {
        Ok(socket) => UnixStream::connect(socket).await.is_ok(),
        Err(_) => false,
    }
}

/// Sends one command and waits for the answer.
pub async fn ask(text: &str) -> Result<String> {
    let mut stream = UnixStream::connect(paths::control_socket()?)
        .await
        .context("dickdive is not running; start it with `dickdive run`")?;
    stream.write_all(text.as_bytes()).await?;
    stream.shutdown().await?;

    let mut answer = String::new();
    stream.read_to_string(&mut answer).await?;
    Ok(answer)
}

pub async fn serve(listener: UnixListener, commander: Commander) -> Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        let commander = commander.clone();
        tokio::spawn(async move {
            if let Err(error) = answer(stream, commander).await {
                tracing::warn!(%error, "control connection failed");
            }
        });
    }
}

async fn answer(mut stream: UnixStream, commander: Commander) -> Result<()> {
    let mut text = String::new();
    stream.read_to_string(&mut text).await?;
    // A new request replaces the one being worked on, unless it answers it.
    if !text.trim().is_empty() && !commander.is_asking() {
        commander.stop();
    }
    let answer = commander.execute(&text).await.to_string();
    stream.write_all(answer.as_bytes()).await?;
    Ok(())
}
