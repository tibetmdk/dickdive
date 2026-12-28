//! Shows things on screen without ever making the caller wait.

use std::future::Future;

use anyhow::Result;
use tokio::sync::{mpsc, watch};

use super::bubble::{Bubble, Shown, newest};
use super::geometry::{to_page, to_screen};
use super::hand::Hand;
use super::input::{self, Input};
use super::proxy::OverlayProxy;
use crate::browser::{Layout, Place, Rect};

/// Owned while the assistant runs, so the shell knows whether it is open.
const BUS_NAME: &str = "io.github.tibetmdk.Dickdive";
pub const BROWSER_CLASS: &str = "brave-browser";

#[derive(Clone)]
pub struct Overlay {
    proxy: OverlayProxy<'static>,
    shown: watch::Sender<Shown>,
    voice: watch::Sender<f64>,
    busy: watch::Sender<bool>,
}

/// Quieter than this is the room, not the person. The orb takes it that way too.
const ROOM: f64 = 0.04;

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
        let shown = keep_current({
            let proxy = proxy.clone();
            move |Shown { asked, bubble }| {
                let proxy = proxy.clone();
                let (kind, text) = bubble.into_parts();
                async move { proxy.show_bubble(kind, &asked, &text).await }
            }
        });
        let voice = keep_current({
            let proxy = proxy.clone();
            move |loudness| {
                let proxy = proxy.clone();
                async move { proxy.hear_voice(loudness).await }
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
            shown,
            voice,
            busy,
        })
    }

    pub fn show(&self, bubble: Bubble) {
        self.shown.send_modify(|shown| shown.turn_to(bubble));
    }

    /// Shows together with what the person asked for, which stays from then on.
    pub fn show_asked(&self, asked: &str, bubble: Bubble) {
        self.shown.send_modify(|shown| {
            shown.asked = newest(asked);
            shown.turn_to(bubble);
        });
    }

    /// The person went on while something else is shown.
    pub fn update_asked(&self, asked: &str) {
        self.shown.send_modify(|shown| shown.asked = newest(asked));
    }

    /// Moves the orb with the voice of the person.
    pub fn hear(&self, loudness: f64) {
        // The noise of the room moves nothing.
        let heard = if loudness < ROOM { 0.0 } else { loudness };
        self.voice
            .send_if_modified(|shown| std::mem::replace(shown, heard) != heard);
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

    /// The real mouse and keyboard.
    pub fn hand(&self) -> Hand {
        Hand::new(self.proxy.clone())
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

    /// Draws a frame around a part of the screen.
    pub fn draw(&self, area: Rect, note: &str) {
        let (proxy, note) = (self.proxy.clone(), note.to_owned());
        in_background(async move {
            let Rect {
                x,
                y,
                width,
                height,
            } = area;
            proxy.highlight(x, y, width, height, &note).await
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

    /// Which part of the page in Brave is at a place on the screen.
    pub async fn page_at(&self, layout: Layout, at: (f64, f64)) -> Option<Place> {
        let (x, y, width, height) = self.proxy.find_window(BROWSER_CLASS).await.ok()?;
        let window = Rect {
            x,
            y,
            width,
            height,
        };
        to_page(layout, window, at)
    }

    /// Where something on the page is on the screen.
    pub async fn locate(&self, layout: Layout, rect: Rect) -> zbus::Result<Rect> {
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
