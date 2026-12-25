//! Works out where on the screen a deed really belongs before it is done.

use std::sync::Arc;

use anyhow::{Context, Result};

use super::doer::{Doer, Done};
use super::sight::without_bubble;
use crate::aim::{Found, Slider};
use crate::browser::Rect;
use crate::live::{Deed, Point};
use crate::senses::{enlarge, frame};

/// How long each side of an enlarged picture is, as a part of the screen's width.
/// It is square, because the model now and then counts as if every picture was.
const CLOSEUP: f64 = 0.15;

const NOT_YET: &str = "henüz tıklanmadı";
const WHERE: &str = "Kırmızı çerçeveyi program çizdi: ilk gösterdiğin yer. Hedef onun içinde ya da hemen yanındadır; bir listedeyse satırını değiştirme. Hedefin tam ortasının bu büyütülmüş görüntüdeki yerini aim ile ver. Hedef burada değilse aim çağırma, başka bir adım at.";
const ELSEWHERE: &str =
    "Verdiğin yer hedefin penceresinin dışında kaldı, o yüzden tıklanmadı. Görüntüye yeniden bak.";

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

    pub fn spot(&self) -> Option<Point> {
        match self {
            Self::Spot(found) => Some(found.spot),
            _ => None,
        }
    }

    /// The place of a click that nobody but the model vouches for.
    pub fn guessed(&self) -> Option<Point> {
        match self {
            Self::Spot(found) if found.is_guess() => Some(found.spot),
            _ => None,
        }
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
    /// The middle of the enlarged picture, unless that is at the edge of the screen.
    place: Point,
    /// Whose place it was taken around.
    owner: Option<Owner>,
}

/// A window by its process and area. The desktop itself has none.
type Owner = Option<(u32, Rect)>;

impl Doer {
    pub(super) async fn take_aim(&self, deed: Deed) -> Result<Aimed> {
        let waiting = self.waiting.lock().unwrap().take();
        let target = match &deed {
            Deed::Click {
                at, what, small, ..
            } => {
                let about = about(&deed);
                let guess = self.on_screen(*at);
                let found = self.find(guess, what, &about, *small).await;
                if let Some(found) = &found {
                    let off = (found.spot.0 - guess.0).hypot(found.spot.1 - guess.1);
                    tracing::info!(?guess, spot = ?found.spot, off = off.round(), "found it");
                } else {
                    tracing::info!(?guess, small, "nobody knows this place");
                }
                if found.is_none()
                    && *small
                    && let Some(done) = self.look_for(guess, what, &deed).await
                {
                    return Ok(Aimed::Unsure(done));
                }
                Target::Spot(found.unwrap_or(Found::guess(guess)))
            }
            Deed::Aim { at } => {
                let Waiting {
                    click,
                    place,
                    owner,
                } = waiting
                    .context("aim yalnızca büyütülmüş görüntüden sonra çağrılır, click kullan")?;
                let spot = within(self.around(place), *at);
                tracing::info!(?spot, "aimed in the closeup");
                if let Some(owner) = owner
                    && self.owner_of(spot).await.is_some_and(|it| it != owner)
                {
                    tracing::info!("that is in another window");
                    // Only once: the first guess may have been the wrong one.
                    let ask = format!("{ELSEWHERE} {WHERE}");
                    if let Some(done) = self.look_closer(place, None, &click, NOT_YET, ask).await {
                        return Ok(Aimed::Unsure(done));
                    }
                }
                // Enlarged, a button shows no more what its row is about.
                let right = self.finder.right_row(spot, &about(&click)).await;
                if let Some(right) = right {
                    tracing::info!(?right, "that is in the wrong row");
                }
                let found = Found::guess(right.unwrap_or(spot));
                return Ok(Aimed::At(click, Target::Spot(found)));
            }
            Deed::SetSlider { at, what, .. } => {
                let slider = self.finder.find_slider(self.on_screen(*at), what).await?;
                Target::Slider(slider)
            }
            _ => Target::None,
        };
        Ok(Aimed::At(deed, target))
    }

    /// Finds what is meant around a place, or by its name somewhere else on the page.
    pub(super) async fn find(
        &self,
        guess: Point,
        what: &str,
        about: &str,
        small: bool,
    ) -> Option<Found> {
        let found = self.finder.find(guess, what, about, small).await;
        if found.as_ref().is_some_and(|found| found.is_called(what)) {
            return found;
        }
        let Some(brought) = self.finder.bring(guess, what).await else {
            return found;
        };
        tracing::info!("it was out of view");
        self.approved.lock().unwrap().page_scrolled();
        Some(brought)
    }

    /// Shows the surroundings of a place, for the model to find its target in.
    async fn look_for(&self, place: Point, what: &str, click: &Deed) -> Option<Done> {
        let owner = self.owner_of(place).await;
        let ask = format!("Aranan: {what}\n{WHERE}");
        self.look_closer(place, owner, click, NOT_YET, ask).await
    }

    /// Takes an enlarged picture, and keeps the click for later.
    pub(super) async fn look_closer(
        &self,
        place: Point,
        owner: Option<Owner>,
        click: &Deed,
        told: &'static str,
        ask: String,
    ) -> Option<Done> {
        let area = self.around(place);
        let picture = async { enlarge(&self.hand.closeup(area).await?).await };
        let jpeg = match picture.await {
            Ok(jpeg) => jpeg,
            Err(error) => {
                tracing::warn!("no closer look: {error:#}");
                return None;
            }
        };
        let jpeg = without_bubble(jpeg, &self.hand, area).await;
        *self.closeup.lock().unwrap() = Some((area, Arc::new(jpeg.clone())));
        let click = click.clone();
        *self.waiting.lock().unwrap() = Some(Waiting {
            click,
            place,
            owner,
        });
        // Enlarged, a list shows only its buttons and not whose they are.
        let guess = (
            (place.0 - area.x) / area.width,
            (place.1 - area.y) / area.height,
        );
        let jpeg = frame(jpeg, guess).await;
        Some(Done::Closeup { told, ask, jpeg })
    }

    /// The square around a place that an enlarged picture shows.
    pub(super) fn around(&self, (x, y): Point) -> Rect {
        let screen = self.screen.area;
        let side = (screen.width * CLOSEUP).min(screen.height).round();
        let along = |at: f64, start: f64, length: f64| {
            (at - side / 2.0)
                .clamp(start, start + length - side)
                .round()
        };
        Rect {
            x: along(x, screen.x, screen.width),
            y: along(y, screen.y, screen.height),
            width: side,
            height: side,
        }
    }

    /// Returns nothing when that cannot be told.
    pub(super) async fn owner_of(&self, place: Point) -> Option<Owner> {
        let view = self.hand.look_at(place).await.ok()?;
        match (view.window, view.targets) {
            (Some(window), _) => Some(Some((window.pid, window.area))),
            (None, Some(_)) => Some(None),
            (None, None) => None,
        }
    }
}

/// What the model says about a click.
fn about(click: &Deed) -> String {
    let Deed::Click { what, effect, .. } = click else {
        return String::new();
    };
    format!("{what} {}", effect.as_deref().unwrap_or_default())
}

fn within(area: Rect, (x, y): Point) -> Point {
    (area.x + x * area.width, area.y + y * area.height)
}
