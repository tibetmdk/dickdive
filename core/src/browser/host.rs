//! The process Brave starts. It only moves messages between Brave's pipes and
//! the assistant's socket, and outlives restarts of the assistant.

use std::time::Duration;

use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Stdin, Stdout};
use tokio::net::UnixStream;

use super::framing;
use crate::paths;

const RETRY_DELAY: Duration = Duration::from_millis(500);

enum Ended {
    Browser,
    Assistant,
}

pub async fn run() -> Result<()> {
    let mut from_browser = spawn_reader(tokio::io::stdin());
    let mut to_browser = tokio::io::stdout();
    let socket = paths::browser_socket()?;

    loop {
        if from_browser.is_closed() {
            return Ok(());
        }
        if let Ok(stream) = UnixStream::connect(&socket).await
            && let Ended::Browser = relay(stream, &mut from_browser, &mut to_browser).await?
        {
            return Ok(());
        }
        tokio::time::sleep(RETRY_DELAY).await;
    }
}

type Messages = tokio::sync::mpsc::Receiver<Vec<u8>>;

/// Reads in its own task, because a half-read message must not be cancelled.
fn spawn_reader(mut stdin: Stdin) -> Messages {
    let (sender, receiver) = tokio::sync::mpsc::channel(16);
    tokio::spawn(async move {
        while let Ok(Some(message)) = framing::read(&mut stdin).await {
            if sender.send(message).await.is_err() {
                break;
            }
        }
    });
    receiver
}

async fn relay(
    stream: UnixStream,
    from_browser: &mut Messages,
    to_browser: &mut Stdout,
) -> Result<Ended> {
    let (reader, mut writer) = stream.into_split();
    let mut requests = BufReader::new(reader).lines();

    loop {
        tokio::select! {
            message = from_browser.recv() => {
                let Some(mut message) = message else { return Ok(Ended::Browser) };
                message.push(b'\n');
                if writer.write_all(&message).await.is_err() {
                    return Ok(Ended::Assistant);
                }
            }
            request = requests.next_line() => match request {
                Ok(Some(request)) => framing::write(to_browser, request.as_bytes()).await?,
                _ => return Ok(Ended::Assistant),
            },
        }
    }
}
