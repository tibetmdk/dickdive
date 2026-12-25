//! Notices when a click had no effect. The model takes every click for a hit,
//! and goes on to change other things when it does not get what it expected.

use std::sync::Arc;

use anyhow::{Result, bail};

use super::doer::{Doer, Done};
use super::effect::loading_keys;
use super::sight::without_bubble;
use crate::browser::Rect;
use crate::live::{Deed, Point};
use crate::senses::{
    Difference, Ignored, Picture, Screen, Settled, compare, enlarge, has_changed_at,
};

/// After this many clicks in vain it is given up.
const MOST: u32 = 2;

/// The ring around the pointer and the pointer itself, on the screen.
const POINTER: f64 = 30.0;
/// The bubble has a shadow around it.
const SHADOW: f64 = 20.0;

/// What a pointer covers of a small button, in both directions.
const COVERED: f64 = 14.0;

const CLICKED: &str = "tıklandı, ama ekranda bir şey değişmedi";
const PRESSED: &str = "yapıldı, ekranda bir şey değişmedi";
const AT_THE_END: &str =
    "ekran kaymadı: sonuna gelindi ya da burası kaymıyor. Aşağı kaydırmayı bırak";
const AT_THE_TOP: &str =
    "ekran kaymadı: başına gelindi ya da burası kaymıyor. Yukarı kaydırmayı bırak";
const NOT_DRAWN: &str = "çizilmedi: ekranda hiçbir çizgi belirmedi. Görüntüye bak: tuval henüz yüklenmediyse wait ile bekle, alan yanlışsa boş tuvali ver, kalem seçili değilse seç. Olmuyorsa çizemediğini finish ile söyle";
const SEARCH: &str = ", sayfada bir şey arıyorsan find_on_page ile ara";
const LOOK: &str = "Tıklandı ama ekranda bir şey değişmedi, büyük ihtimalle ıskalandı. Bu, tıklanan yerin büyütülmüş görüntüsü; tıklanan yer kırmızı çerçevede. Hedef zaten istenen hâle geldiyse devam et. Gelmediyse hedefin tam ortasını aim ile ver. Yerine başka bir şeyi değiştirme.";

impl Doer {
    /// Compares the screen before and after a click on a guessed place.
    pub(super) async fn check_click(
        &self,
        click: &Deed,
        spot: Point,
        before: Picture,
        settled: Settled,
    ) -> Result<Done> {
        let missed = self.missed.lock().unwrap().take();
        let Deed::Click { what, small, .. } = click else {
            return Ok(Done::Said("yapıldı".to_owned()));
        };
        let Settled { picture, ignored } = settled;
        let place = self.in_picture(Rect {
            x: spot.0,
            y: spot.1,
            width: 0.0,
            height: 0.0,
        });
        // Whether a video answered cannot be told from how it moves anyway.
        let difference = match ignored.motion.is_at((place.x, place.y)) {
            true => Difference::Unclear,
            false => compare(before, picture, ignored).await,
        };
        if let Some(told) = told_by(difference, click) {
            // Of a small button it is said below what became of it.
            if !small || difference != Difference::Slightly {
                // A small one was aimed at in an enlarged picture.
                return Ok(match *small && difference == Difference::Changed {
                    true => Done::Worked(told),
                    false => Done::Said(told),
                });
            }
        } else if !small {
            // Clicking into a field, for example, shows no more than a caret.
            return Ok(Done::Said(CLICKED.to_owned()));
        }
        // A small button may show under the pointer that it was hit. Clicked again
        // it would go back to what it was.
        if self.changed_under(spot).await {
            let told = format!("“{what}” tıklandı, görünüşü değişti");
            return Ok(Done::Worked(told));
        }
        let times = match missed {
            Some((before, times)) if before == *what => times + 1,
            _ => 1,
        };
        tracing::info!(times, "nothing changed");
        if times >= MOST {
            bail!(
                "{times} kez tıklandı, ekranda bir şey değişmedi. İstenen olmadıysa başka bir şeye dokunma, yapamadığını finish ile söyle"
            );
        }
        *self.missed.lock().unwrap() = Some((what.clone(), times));
        let ask = format!("Aranan: {what}\n{LOOK}");
        let look = self.look_closer(spot, None, click, CLICKED, ask);
        Ok(look.await.unwrap_or(Done::Said(CLICKED.to_owned())))
    }

    /// Tells what came of a click on something whose place was known.
    pub(super) async fn check_found(
        &self,
        click: &Deed,
        before: Picture,
        settled: Settled,
    ) -> Result<Done> {
        let difference = compare(before, settled.picture, settled.ignored).await;
        // It was hit for sure, so no change is nothing to worry about.
        let told = told_by(difference, click).or_else(|| told_by(Difference::Unclear, click));
        let told = told.unwrap_or_default();
        Ok(match difference {
            Difference::Changed | Difference::Slightly => Done::Worked(told),
            Difference::Unclear | Difference::Unchanged => Done::Said(told),
        })
    }

    /// Tells what came of scrolling, drawing and of keys. Without being told that there is
    /// nothing left to scroll to, the model goes on and on.
    pub(super) async fn check_rest(
        &self,
        deed: &Deed,
        in_browser: bool,
        before: Picture,
        settled: Settled,
        done: String,
    ) -> Result<Done> {
        match deed {
            // They look for themselves whether it has worked.
            Deed::SetSystem { .. }
            | Deed::SetMedia { .. }
            | Deed::OpenApp { .. }
            | Deed::Fill { .. }
            | Deed::OpenAddress { .. } => {
                return Ok(Done::Worked(done));
            }
            Deed::Scroll { .. } | Deed::Sketch { .. } => {}
            deed if loading_keys(deed).is_some() => {}
            _ => return Ok(Done::Said(done)),
        }
        let difference = compare(before, settled.picture, settled.ignored).await;
        let search = if in_browser { SEARCH } else { "" };
        Ok(Done::Said(match (deed, difference) {
            // Even a small star changes far more than that.
            (Deed::Sketch { .. }, Difference::Unchanged | Difference::Slightly) => {
                bail!(NOT_DRAWN)
            }
            (Deed::Scroll { down: true, .. }, Difference::Unchanged) => {
                format!("{AT_THE_END}{search}")
            }
            (Deed::Scroll { .. }, Difference::Unchanged) => format!("{AT_THE_TOP}{search}"),
            (Deed::Press { .. }, Difference::Changed) => {
                return Ok(Done::Worked("yapıldı, ekran değişti".to_owned()));
            }
            (Deed::Press { .. }, Difference::Unchanged) => PRESSED.to_owned(),
            _ => done,
        }))
    }

    /// Compares the place with how it looked before the click. Says yes when
    /// that is not known.
    async fn changed_under(&self, spot: Point) -> bool {
        let Some((area, before)) = self.closeup.lock().unwrap().take() else {
            return true;
        };
        let picture = async { enlarge(&self.hand.closeup(area).await?).await };
        let Ok(after) = picture.await else {
            return true;
        };
        let after = without_bubble(after, &self.hand, area).await;
        let place = Rect {
            x: (spot.0 - COVERED - area.x) / area.width,
            y: (spot.1 - COVERED - area.y) / area.height,
            width: 2.0 * COVERED / area.width,
            height: 2.0 * COVERED / area.height,
        };
        has_changed_at(before, Arc::new(after), place).await
    }

    /// Whether the screen is not any more what the model last saw.
    pub(super) async fn has_moved_on(&self, seen: Picture, screen: &Screen) -> bool {
        let pointer = *self.pointer.lock().unwrap();
        let ours = self.ours(pointer, None, Vec::new()).await;
        let motion = screen.view().settling().learn(ours.clone());
        let ignored = Ignored {
            ours,
            motion: motion.await.unwrap_or_default(),
        };
        compare(seen, screen.latest(), ignored).await != Difference::Unchanged
    }

    /// Where the screen changes because of us, as fractions of it: around the
    /// pointer, and wherever the bubble is or was.
    pub(super) async fn ours(
        &self,
        spot: Option<Point>,
        left: Option<Point>,
        bubble: Vec<Rect>,
    ) -> Vec<Rect> {
        let pointer = |(x, y): Point| Rect {
            x: x - POINTER,
            y: y - POINTER,
            width: 2.0 * POINTER,
            height: 2.0 * POINTER,
        };
        let grown = |area: Rect| Rect {
            x: area.x - SHADOW,
            y: area.y - SHADOW,
            width: area.width + 2.0 * SHADOW,
            height: area.height + 2.0 * SHADOW,
        };
        let now = self.hand.bubble_areas().await.unwrap_or_default();
        let pointers = [spot, left].into_iter().flatten().map(pointer);
        let bubbles = bubble.into_iter().chain(now).chain([self.screen.orb]);
        pointers
            .chain(bubbles.map(grown))
            .map(|area| self.in_picture(area))
            .collect()
    }
}

/// Whether something was done without anything coming of it.
pub fn is_in_vain(told: &str) -> bool {
    told.starts_with(CLICKED) || told.starts_with(PRESSED)
}

/// How a change is put to the model, or nothing when there was none. Said by
/// name, because the step may only have been called "aim", and with what it was
/// for, because many hearts look the same.
fn told_by(difference: Difference, click: &Deed) -> Option<String> {
    let Deed::Click { what, effect, .. } = click else {
        return None;
    };
    let effect = effect
        .as_deref()
        .map_or(String::new(), |it| format!(" ({it})"));
    let clicked = format!("“{what}” tıklandı{effect}");
    Some(match difference {
        Difference::Changed => format!("{clicked}, ekran değişti"),
        Difference::Slightly => format!("{clicked}, ekranda küçük bir yer değişti"),
        Difference::Unclear => clicked,
        Difference::Unchanged => return None,
    })
}
