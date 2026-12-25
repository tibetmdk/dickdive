//! What the model gets to see of the screen: everything but our own bubble.

use std::time::Duration;

use super::doer::Doer;
use crate::browser::Rect;
use crate::senses::{Picture, Screen, paint_over};
use crate::shell::{Bubble, Hand, WorkScreen};

/// The bubble throws a shadow and may still be growing.
const MARGIN: f64 = 6.0;

pub struct Sight {
    pub screen: Screen,
    /// The last picture the model was shown, as it was taken.
    shown: Picture,
    /// The one it was asked about, which is what it goes by.
    asked: Picture,
}

impl Sight {
    pub fn new(screen: Screen) -> Self {
        Self {
            screen,
            shown: Picture::default(),
            asked: Picture::default(),
        }
    }

    /// Looks at another screen when the work has moved there, or when the model
    /// wanted to see it. Where the person clicks meanwhile does not matter.
    pub async fn follow(&mut self, doer: &mut Doer) {
        let now = doer.screens.lock().unwrap().seen().clone();
        if now.name == doer.screen.name {
            return;
        }
        match Screen::watch(&now).await {
            Ok(screen) => (self.screen, doer.screen) = (screen, now),
            Err(error) => tracing::warn!("cannot look at the other screen: {error:#}"),
        }
    }

    pub fn asked(&self) -> Picture {
        self.asked.clone()
    }

    /// For asking the model about.
    pub async fn look(&mut self, hand: &Hand, screen: &WorkScreen) -> Vec<u8> {
        self.shown = self.screen.latest();
        self.asked = self.shown.clone();
        without_bubble(self.shown.to_vec(), hand, screen.area).await
    }

    /// For in between. Returns nothing when the model has seen it already.
    pub async fn look_again(&mut self, hand: &Hand, screen: &WorkScreen) -> Option<Vec<u8>> {
        let latest = self.screen.latest();
        if latest == self.shown {
            return None;
        }
        self.shown = latest;
        Some(without_bubble(self.shown.to_vec(), hand, screen.area).await)
    }
}

/// Until then the bubble can still be seen in pictures.
const BUBBLE_LEAVES: Duration = Duration::from_millis(300);

impl Doer {
    /// Takes our texts away, so that what is behind them can be seen.
    pub(super) async fn uncover(&self) {
        let nothing = Bubble::Working(String::new());
        self.overlay.show_asked("", nothing);
        tokio::time::sleep(BUBBLE_LEAVES).await;
    }
}

/// Paints over the bubble in a picture of a part of the screen.
pub async fn without_bubble(jpeg: Vec<u8>, hand: &Hand, part: Rect) -> Vec<u8> {
    let areas = hand.bubble_areas().await.unwrap_or_else(|error| {
        tracing::debug!("the bubble stays in the picture: {error:#}");
        Vec::new()
    });
    let in_picture = |area: Rect| Rect {
        x: (area.x - MARGIN - part.x) / part.width,
        y: (area.y - MARGIN - part.y) / part.height,
        width: (area.width + 2.0 * MARGIN) / part.width,
        height: (area.height + 2.0 * MARGIN) / part.height,
    };
    paint_over(jpeg, areas.into_iter().map(in_picture).collect()).await
}
