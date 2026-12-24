//! Shows things on screen without ever making the caller wait.

use std::future::Future;

use anyhow::Result;
use futures_util::StreamExt;
use tokio::sync::mpsc;

use super::geometry::{center, to_screen};
use super::proxy::OverlayProxy;
use crate::browser::{Layout, Rect};

/// Owned while the assistant runs, so the shell knows whether it is open.
const BUS_NAME: &str = "io.github.tibetmdk.Dickdive";
const BROWSER_CLASS: &str = "brave-browser";

#[derive(Clone)]
pub struct Overlay {
    proxy: OverlayProxy<'static>,
}

impl Overlay {
    pub async fn connect() -> Result<Self> {
        let connection = zbus::Connection::session().await?;
        connection.request_name(BUS_NAME).await?;
        Ok(Self {
            proxy: OverlayProxy::new(&connection).await?,
        })
    }

    pub fn show_bubble(&self, text: &str) {
        let (proxy, text) = (self.proxy.clone(), text.to_owned());
        in_background(async move { proxy.show_bubble(&text).await });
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

/// The overlay is optional: without the shell extension commands still work.
fn in_background(work: impl Future<Output = zbus::Result<()>> + Send + 'static) {
    tokio::spawn(async move {
        if let Err(error) = work.await {
            tracing::debug!(%error, "overlay unavailable");
        }
    });
}
