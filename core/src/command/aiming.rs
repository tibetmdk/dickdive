//! Works out where on the screen a deed really belongs before it is done.

use anyhow::{Context, Result};

use super::doer::{Doer, Done};
use crate::aim::{Found, Slider};
use crate::browser::Rect;
use crate::live::{Deed, Point};
use crate::senses::enlarge;

/// How much of the screen an enlarged picture shows, in both directions.
const CLOSEUP: f64 = 0.2;

/// What a deed is done to.
pub enum Target {
    /// It has no place of its own.
    None,
    Spot(Found),
    Slider(Slider),
}

impl Target {
    /// What it is really called, when that is known.
    pub fn name(&self) -> Option<String> {
        let name = match self {
            Self::None => None,
            Self::Spot(found) => found.name.clone(),
            Self::Slider(slider) => Some(slider.target.name.clone()),
        };
        name.filter(|name| !name.is_empty())
    }
}

pub enum Aimed {
    At(Deed, Target),
    /// Nobody knows the place, and it is too small to guess.
    Unsure(Done),
}

/// A click that waits for a closer look.
#[derive(Debug, Clone)]
pub struct Waiting {
    click: Deed,
    /// The part of the screen in the enlarged picture.
    area: Rect,
}

impl Doer {
    pub(super) async fn take_aim(&self, deed: Deed) -> Result<Aimed> {
        let waiting = self.waiting.lock().unwrap().take();
        let target = match &deed {
            Deed::Click {
                at, what, small, ..
            } => {
                let guess = self.on_screen(*at);
                let found = self.finder.find(guess, what, *small).await;
                if let Some(found) = &found {
                    let off = (found.spot.0 - guess.0).hypot(found.spot.1 - guess.1);
                    tracing::info!(?guess, spot = ?found.spot, off = off.round(), "found it");
                } else {
                    tracing::info!(?guess, small, "nobody knows this place");
                }
                if found.is_none()
                    && *small
                    && let Some(done) = self.look_closer(guess, what, &deed).await
                {
                    return Ok(Aimed::Unsure(done));
                }
                Target::Spot(found.unwrap_or(Found::guess(guess)))
            }
            Deed::Aim { at } => {
                let Waiting { click, area } = waiting
                    .context("aim yalnızca büyütülmüş görüntüden sonra çağrılır, click kullan")?;
                let spot = within(area, *at);
                tracing::info!(?spot, "aimed in the closeup");
                return Ok(Aimed::At(click, Target::Spot(Found::guess(spot))));
            }
            Deed::SetSlider { at, what, .. } => {
                let slider = self.finder.find_slider(self.on_screen(*at), what).await?;
                Target::Slider(slider)
            }
            _ => Target::None,
        };
        Ok(Aimed::At(deed, target))
    }

    /// Takes an enlarged picture around a place, and keeps the click for later.
    async fn look_closer(&self, (x, y): Point, what: &str, click: &Deed) -> Option<Done> {
        let screen = self.screen.area;
        let (width, height) = (screen.width * CLOSEUP, screen.height * CLOSEUP);
        let along = |at: f64, length: f64, start: f64, end: f64| {
            (at - length / 2.0).clamp(start, end - length).round()
        };
        let area = Rect {
            x: along(x, width, screen.x, screen.x + screen.width),
            y: along(y, height, screen.y, screen.y + screen.height),
            width: width.round(),
            height: height.round(),
        };
        let picture = async { enlarge(&self.hand.closeup(area).await?).await };
        let jpeg = match picture.await {
            Ok(jpeg) => jpeg,
            Err(error) => {
                tracing::warn!("no closer look: {error:#}");
                return None;
            }
        };
        let click = click.clone();
        *self.waiting.lock().unwrap() = Some(Waiting { click, area });
        let what = what.to_owned();
        Some(Done::Closeup { what, jpeg })
    }
}

fn within(area: Rect, (x, y): Point) -> Point {
    (area.x + x * area.width, area.y + y * area.height)
}
