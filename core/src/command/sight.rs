//! What the model gets to see of the screen: everything but our own bubble.

use crate::browser::Rect;
use crate::senses::{Picture, Screen, paint_over};
use crate::shell::{Hand, WorkScreen};

/// The bubble throws a shadow and may still be growing.
const MARGIN: f64 = 6.0;

pub struct Sight {
    pub screen: Screen,
    /// The last picture the model was shown, as it was taken.
    shown: Picture,
}

impl Sight {
    pub fn new(screen: Screen) -> Self {
        Self {
            screen,
            shown: Picture::default(),
        }
    }

    pub async fn look(&mut self, hand: &Hand, screen: &WorkScreen) -> Vec<u8> {
        self.shown = self.screen.latest();
        without_bubble(self.shown.to_vec(), hand, screen.area).await
    }

    /// Returns nothing when the model has seen it already.
    pub async fn look_again(&mut self, hand: &Hand, screen: &WorkScreen) -> Option<Vec<u8>> {
        if self.screen.latest() == self.shown {
            return None;
        }
        Some(self.look(hand, screen).await)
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
