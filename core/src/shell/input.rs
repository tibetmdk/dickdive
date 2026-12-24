//! What the person does in the shell.

use anyhow::Result;
use futures_util::StreamExt;
use tokio::sync::mpsc;

use super::proxy::OverlayProxy;

pub enum Input {
    /// The bubble was opened.
    Opened,
    /// A request was typed into the bubble.
    Submitted(String),
    /// Escape was pressed while the assistant was working.
    Stopped,
}

pub async fn forward(proxy: &OverlayProxy<'_>, inputs: mpsc::Sender<Input>) -> Result<()> {
    let mut opened = proxy.receive_opened().await?;
    let mut submitted = proxy.receive_submitted().await?;
    let mut stopped = proxy.receive_stopped().await?;
    loop {
        let input = tokio::select! {
            Some(_) = opened.next() => Input::Opened,
            Some(signal) = submitted.next() => Input::Submitted(signal.args()?.text.to_owned()),
            Some(_) = stopped.next() => Input::Stopped,
            else => return Ok(()),
        };
        inputs.send(input).await?;
    }
}
