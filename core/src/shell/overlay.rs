//! Shows things on screen without ever making the caller wait.

use std::future::Future;

use anyhow::Result;
use tokio::sync::{mpsc, watch};

use super::bubble::Bubble;
use super::geometry::{center, to_screen};
use super::input::{self, Input};
use super::proxy::OverlayProxy;
use crate::browser::{Layout, Rect};

/// Owned while the assistant runs, so the shell knows whether it is open.
const BUS_NAME: &str = "io.github.tibetmdk.Dickdive";
const BROWSER_CLASS: &str = "brave-browser";

#[derive(Clone)]
pub struct Overlay {
    proxy: OverlayProxy<'static>,
    bubble: watch::Sender<Bubble>,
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
            move |bubble: Bubble| {
                let proxy = proxy.clone();
                let (kind, text, level) = bubble.into_parts();
                async move { proxy.show_bubble(kind, &text, level).await }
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

    pub fn show(&self, bubble: Bubble) {
        self.bubble.send_replace(bubble);
    }

    pub fn hide_bubble(&self) {
        let proxy = self.proxy.clone();
        in_background(async move { proxy.hide_bubble().await });
    }

    /// Types a text into the application in front.
    pub fn insert_text(&self, text: &str) {
        let (proxy, text) = (self.proxy.clone(), text.to_owned());
        in_background(async move { proxy.insert_text(&text).await });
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

    pub fn clear_highlight(&self) {
        let proxy = self.proxy.clone();
        in_background(async move { proxy.clear_highlight().await });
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

/// The overlay is optional: without the shell extension commands still work.
fn in_background(work: impl Future<Output = zbus::Result<()>> + Send + 'static) {
    tokio::spawn(async move {
        if let Err(error) = work.await {
            tracing::debug!(%error, "overlay unavailable");
        }
    });
}
