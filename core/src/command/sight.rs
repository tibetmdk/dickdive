//! What the model gets to see of the screen: everything but our own bubble.

use super::doer::Doer;
use crate::browser::Rect;
use crate::senses::{Picture, Screen, paint_over, paste};
use crate::shell::{Hand, WorkScreen};

/// The bubble throws a shadow and may still be growing.
const MARGIN: f64 = 24.0;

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

    /// Stops looking, and keeps the last picture.
    pub fn rest(&mut self) {
        self.screen.rest();
    }

    pub async fn wake(&mut self, screen: &WorkScreen, hand: &Hand) {
        match Screen::watch(screen, hand).await {
            Ok(screen) => self.screen = screen,
            Err(error) => tracing::warn!("cannot look at the screen: {error:#}"),
        }
    }

    /// Looks at another screen when the work has moved there, or when the model
    /// wanted to see it. Where the person clicks meanwhile does not matter. Returns
    /// what to tell the model when that screen cannot be shown.
    pub async fn follow(&mut self, doer: &mut Doer) -> Option<String> {
        let now = doer.screens.lock().unwrap().seen().clone();
        if now.name == doer.screen.name {
            return None;
        }
        match Screen::watch(&now, &doer.hand).await {
            Ok(screen) => {
                (self.screen, doer.screen) = (screen, now);
                None
            }
            Err(error) => {
                tracing::warn!("cannot look at the other screen: {error:#}");
                let seen = doer.screen.clone();
                let told = format!(
                    ". AMA {} ekranı gösterilemiyor: görüntü hâlâ {} ekranından geliyor, tuşlar da oraya gider. Orada görmeden bir şey yapma",
                    now.title, seen.title
                );
                doer.screens.lock().unwrap().stay_with(seen);
                Some(told)
            }
        }
    }

    pub fn asked(&self) -> Picture {
        self.asked.clone()
    }

    /// For asking the model about.
    pub async fn look(&mut self, hand: &Hand, screen: &WorkScreen) -> Vec<u8> {
        self.shown = self.screen.latest();
        self.asked = self.shown.clone();
        without_bubble(self.shown.to_vec(), hand, screen).await
    }

    /// For in between. Returns nothing when the model has seen it already.
    pub async fn look_again(&mut self, hand: &Hand, screen: &WorkScreen) -> Option<Vec<u8>> {
        let latest = self.screen.latest();
        if latest == self.shown {
            return None;
        }
        self.shown = latest;
        Some(without_bubble(self.shown.to_vec(), hand, screen).await)
    }
}

/// Shows what is behind the bubble in a picture of a screen. The person goes on
/// seeing the bubble.
async fn without_bubble(jpeg: Vec<u8>, hand: &Hand, screen: &WorkScreen) -> Vec<u8> {
    let areas = hand.bubble_areas().await.unwrap_or_default();
    // Where the orb is, a picture lies over the stream.
    let Some(area) = around(&areas, screen) else {
        return jpeg;
    };
    let part = Rect {
        x: (area.x - screen.area.x) / screen.area.width,
        y: (area.y - screen.area.y) / screen.area.height,
        width: area.width / screen.area.width,
        height: area.height / screen.area.height,
    };
    match hand.closeup(area).await {
        Ok(behind) => paste(jpeg, behind, part).await,
        Err(error) => {
            tracing::warn!("cannot look behind the bubble: {error:#}");
            paint_over(jpeg, vec![part]).await
        }
    }
}

/// All that our bubble takes up on a screen, or nothing when it is on another one.
fn around(areas: &[Rect], screen: &WorkScreen) -> Option<Rect> {
    let all = areas.iter().chain([&screen.orb]);
    let (mut left, mut top) = (f64::MAX, f64::MAX);
    let (mut right, mut bottom) = (f64::MIN, f64::MIN);
    for area in all {
        left = left.min(area.x - MARGIN);
        top = top.min(area.y - MARGIN);
        right = right.max(area.x + area.width + MARGIN);
        bottom = bottom.max(area.y + area.height + MARGIN);
    }
    let whole = screen.area;
    let left = left.max(whole.x).floor();
    let top = top.max(whole.y).floor();
    let width = right.min(whole.x + whole.width).ceil() - left;
    let height = bottom.min(whole.y + whole.height).ceil() - top;
    (width > 0.0 && height > 0.0).then_some(Rect {
        x: left,
        y: top,
        width,
        height,
    })
}
