//! Shows things on screen without ever making the caller wait.

use std::future::Future;

use anyhow::Result;
use futures_util::StreamExt;
use tokio::sync::{mpsc, watch};

use super::geometry::{center, to_screen};
use super::proxy::OverlayProxy;
use crate::browser::{Layout, Rect};

/// Owned while the assistant runs, so the shell knows whether it is open.
const BUS_NAME: &str = "io.github.tibetmdk.Dickdive";
/// More than this does not fit on the screen.
const MAX_BUBBLE_LETTERS: usize = 700;
const BROWSER_CLASS: &str = "brave-browser";

#[derive(Clone)]
pub struct Overlay {
    proxy: OverlayProxy<'static>,
    bubble: watch::Sender<String>,
}

impl Overlay {
    pub async fn connect() -> Result<Self> {
        let connection = zbus::Connection::session().await?;
        connection.request_name(BUS_NAME).await?;
        let proxy = OverlayProxy::new(&connection).await?;
        let (bubble, texts) = watch::channel(String::new());
        tokio::spawn(keep_bubble_current(proxy.clone(), texts));
        Ok(Self { proxy, bubble })
    }

    pub fn show_bubble(&self, text: &str) {
        self.bubble.send_replace(shorten(text));
    }

    pub fn point_at(&self, layout: Layout, rect: Rect) {
        let overlay = self.clone();
        in_background(async move {
            let (x, y) = center(overlay.locate(layout, rect).await?);
            overlay.proxy.move_cursor(x, y).await
        });
    }

    pub fn highlight(&self, layout: Layout, rect: Rect, note: &str) {
        let (overlay, note) = (self.clone(), note.to_owned());
        in_background(async move {
            let area = overlay.locate(layout, rect).await?;
            overlay
                .proxy
                .highlight(area.x, area.y, area.width, area.height, &note)
                .await
        });
    }

    /// Passes on every command typed into the bubble.
    pub async fn forward_submissions(&self, commands: mpsc::Sender<String>) -> Result<()> {
        let mut submissions = self.proxy.receive_submitted().await?;
        while let Some(submission) = submissions.next().await {
            commands.send(submission.args()?.text.to_owned()).await?;
        }
        Ok(())
    }

    async fn locate(&self, layout: Layout, rect: Rect) -> zbus::Result<Rect> {
        let (x, y, width, height) = self.proxy.find_window(BROWSER_CLASS).await?;
        Ok(to_screen(
            layout,
            Rect {
                x,
                y,
                width,
                height,
            },
            rect,
        ))
    }
}

/// Shows the newest text. A streamed answer changes faster than the screen, so
/// texts that are already out of date are skipped, and the order is kept.
async fn keep_bubble_current(proxy: OverlayProxy<'static>, mut texts: watch::Receiver<String>) {
    while texts.changed().await.is_ok() {
        let text = texts.borrow_and_update().clone();
        if let Err(error) = proxy.show_bubble(&text).await {
            tracing::debug!(%error, "overlay unavailable");
        }
    }
}

fn shorten(text: &str) -> String {
    match text.char_indices().nth(MAX_BUBBLE_LETTERS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// The overlay is optional: without the shell extension commands still work.
fn in_background(work: impl Future<Output = zbus::Result<()>> + Send + 'static) {
    tokio::spawn(async move {
        if let Err(error) = work.await {
            tracing::debug!(%error, "overlay unavailable");
        }
    });
}
