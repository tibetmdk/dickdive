//! Shows things on screen without ever making the caller wait.

use std::future::Future;

use anyhow::Result;
use tokio::sync::{mpsc, watch};

use super::geometry::{center, to_screen};
use super::input::{self, Input};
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
    busy: watch::Sender<bool>,
}

/// Proof that the assistant is working.
pub struct Busy(watch::Sender<bool>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.send_replace(false);
    }
}

impl Overlay {
    pub async fn connect() -> Result<Self> {
        let connection = zbus::Connection::session().await?;
        connection.request_name(BUS_NAME).await?;
        let proxy = OverlayProxy::new(&connection).await?;
        let bubble = keep_current({
            let proxy = proxy.clone();
            move |text: String| {
                let proxy = proxy.clone();
                async move { proxy.show_bubble(&text).await }
            }
        });
        let busy = keep_current({
            let proxy = proxy.clone();
            move |busy| {
                let proxy = proxy.clone();
                async move { proxy.set_busy(busy).await }
            }
        });
        Ok(Self {
            proxy,
            bubble,
            busy,
        })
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

    /// Marks the assistant as working until the returned value is dropped.
    pub fn busy(&self) -> Busy {
        self.busy.send_replace(true);
        Busy(self.busy.clone())
    }

    /// Passes on what the person does in the shell.
    pub async fn forward_inputs(&self, inputs: mpsc::Sender<Input>) -> Result<()> {
        input::forward(&self.proxy, inputs).await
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

/// Returns a sender whose newest value is always the one on screen. A streamed
/// answer changes faster than the screen, so values that are already out of
/// date are skipped, and the order is kept.
fn keep_current<T, F, Shown>(show: F) -> watch::Sender<T>
where
    T: Clone + Default + Send + Sync + 'static,
    F: Fn(T) -> Shown + Send + 'static,
    Shown: Future<Output = zbus::Result<()>> + Send,
{
    let (sender, mut values) = watch::channel(T::default());
    tokio::spawn(async move {
        while values.changed().await.is_ok() {
            let value = values.borrow_and_update().clone();
            if let Err(error) = show(value).await {
                tracing::debug!(%error, "overlay unavailable");
            }
        }
    });
    sender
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
