//! Takes pictures of a screen one by one, for as long as its stream shows
//! nothing. Now and then the desktop shares a screen on which nothing moves
//! without ever sending its first picture.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::sleep;

use super::Picture;
use super::closeup::shrink;
use crate::browser::Rect;
use crate::shell::Hand;

/// A stream usually begins within 0.2 seconds.
const PATIENCE: Duration = Duration::from_millis(500);
const BETWEEN: Duration = Duration::from_millis(700);

/// Taking pictures, until this is dropped or the stream has begun.
pub struct Stills(JoinHandle<()>);

impl Drop for Stills {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The part of the desk to take pictures of, and how large they are to be.
pub struct Frame {
    pub area: Rect,
    pub size: (u32, u32),
}

impl Stills {
    /// `has_begun` tells whether the stream has shown anything.
    pub fn take(
        hand: Hand,
        frame: Frame,
        pictures: watch::Sender<Picture>,
        has_begun: Arc<AtomicBool>,
    ) -> Self {
        Self(tokio::spawn(async move {
            sleep(PATIENCE).await;
            if !has_begun.load(Ordering::SeqCst) {
                tracing::warn!("the stream shows nothing, taking pictures instead");
            }
            while !has_begun.load(Ordering::SeqCst) {
                let taken = async { shrink(&hand.closeup(frame.area).await?, frame.size).await };
                match taken.await {
                    Ok(jpeg) => put(&pictures, jpeg, &has_begun),
                    Err(error) => tracing::warn!("cannot take a picture either: {error:#}"),
                }
                sleep(BETWEEN).await;
            }
        }))
    }
}

/// What the stream shows is newer, and so is not replaced.
fn put(pictures: &watch::Sender<Picture>, jpeg: Vec<u8>, has_begun: &AtomicBool) {
    pictures.send_if_modified(|shown| {
        let is_news = !has_begun.load(Ordering::SeqCst) && **shown != jpeg;
        if is_news {
            *shown = Arc::new(jpeg);
        }
        is_news
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_replaces_what_the_stream_shows() {
        let (pictures, shown) = watch::channel(Picture::default());
        let has_begun = AtomicBool::new(false);
        put(&pictures, vec![1], &has_begun);
        assert_eq!(**shown.borrow(), [1]);
        has_begun.store(true, Ordering::SeqCst);
        put(&pictures, vec![2], &has_begun);
        assert_eq!(**shown.borrow(), [1]);
    }
}
