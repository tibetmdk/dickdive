//! What the person does in the shell.

use anyhow::Result;
use futures_util::StreamExt;
use tokio::sync::mpsc;

use super::proxy::OverlayProxy;

#[derive(Debug)]
pub enum Input {
    /// The bubble was opened.
    Opened,
    /// The person wants to say a request.
    Speak,
    /// The person wants to say something to be typed.
    Dictate,
    /// A request was typed into the bubble.
    Submitted(String),
    /// Escape was pressed while the assistant was working.
    Stopped,
}

pub async fn forward(proxy: &OverlayProxy<'_>, inputs: mpsc::Sender<Input>) -> Result<()> {
    let mut opened = proxy.receive_opened().await?;
    let mut submitted = proxy.receive_submitted().await?;
    let mut stopped = proxy.receive_stopped().await?;
    let mut spoken = proxy.receive_spoken().await?;
    loop {
        let input = tokio::select! {
            Some(_) = opened.next() => Input::Opened,
            Some(signal) = submitted.next() => Input::Submitted(signal.args()?.text.to_owned()),
            Some(_) = stopped.next() => Input::Stopped,
            Some(signal) = spoken.next() => match signal.args()?.purpose {
                "dictation" => Input::Dictate,
                _ => Input::Speak,
            },
            else => return Ok(()),
        };
        inputs.send(input).await?;
    }
}
