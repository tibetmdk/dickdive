//! Carries out what the live model wants done, with the real mouse and keyboard.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, bail};
use tokio::time::{Instant, timeout};

use super::aiming::{Aimed, Target, Waiting};
use super::arriving::Opened;
use super::asking::Approved;
use super::caution::Surroundings;
use super::consent::Consent;
use super::describe::{describe, passages, state_of};
use super::hush::Hush;
use super::screens::Screens;
use crate::aim::{Finder, Found};
use crate::browser::{BrowserLink, FoundWords, Named, Rect};
use crate::judge::Judge;
use crate::live::{Button, Deed, Point};
use crate::senses::{Ignored, Picture, View};
use crate::shell::{BROWSER_CLASS, Bubble, Hand, Overlay, WorkScreen};

/// A page that takes longer to answer is acted on without its opinion.
pub const PAGE_ANSWERS: Duration = Duration::from_millis(400);
const APP_FILLS: Duration = Duration::from_millis(400);

/// What came of a deed.
#[derive(Debug, Clone, PartialEq)]
pub enum Done {
    Said(String),
    /// Seen to have worked, so that nobody has to look at it once more.
    Worked(String),
    /// Not settled yet: the model has to look at this enlarged picture first.
    Closeup {
        told: &'static str,
        ask: String,
        jpeg: Vec<u8>,
    },
}

impl Done {
    /// Something about it is not as it should be, so it has to be looked at.
    pub fn but(self, note: &str) -> Self {
        match self {
            Self::Said(text) | Self::Worked(text) => Self::Said(format!("{text}{note}")),
            closeup => closeup,
        }
    }

    /// How it is told, unless it is not done yet.
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Said(text) | Self::Worked(text) => Some(text),
            Self::Closeup { .. } => None,
        }
    }
}

#[derive(Clone)]
pub struct Doer {
    pub finder: Finder,
    pub waiting: Arc<Mutex<Option<Waiting>>>,
    /// What was clicked in vain, and how often.
    pub missed: Arc<Mutex<Option<(String, u32)>>>,
    /// Where the pointer was left.
    pub pointer: Arc<Mutex<Option<Point>>>,
    /// The last enlarged picture, and the part of the screen in it.
    pub closeup: Arc<Mutex<Option<(Rect, Picture)>>>,
    pub browser: BrowserLink,
    pub hush: Hush,
    pub overlay: Overlay,
    pub hand: Hand,
    pub consent: Consent,
    pub judge: Judge,
    /// Where the pictures the model sees were taken.
    pub screen: WorkScreen,
    /// Typed, but not sent yet.
    pub typed: Arc<Mutex<Option<String>>>,
    pub previous: Arc<Mutex<Option<Deed>>>,
    /// The model was asked what comes of a click that may be hard to undo.
    pub is_explained: Arc<AtomicBool>,
    /// What the person has said yes to during the current request.
    pub approved: Arc<Mutex<Approved>>,
    pub opened: Arc<Mutex<Opened>>,
    /// Which screen is to be looked at from the next step on.
    pub screens: Arc<Mutex<Screens>>,
}

impl Doer {
    /// Does one thing and waits until its effect can be seen.
    pub async fn perform(self, deed: Deed, request: &str, view: &View) -> Result<Done> {
        let mut settling = view.settling();
        self.want_effect(&deed)?;
        self.take_keyboard(&deed).await?;
        // Finding the place takes a while as well.
        let harm = matches!(deed, Deed::Click { .. }).then(|| {
            let (doer, deed) = (self.clone(), deed.clone());
            tokio::spawn(async move { doer.is_harmful(&deed).await })
        });
        let pointer = *self.pointer.lock().unwrap();
        let motion = settling.learn(self.ours(pointer, None, Vec::new()).await);
        let (deed, target) = match self.take_aim(deed).await? {
            Aimed::At(deed, target) => (deed, target),
            Aimed::Unsure(done) => return Ok(done),
        };
        self.spare_corner(&deed, &target).await?;
        // What was there before is no news.
        let (place, _, is_harmful, origin) = tokio::join!(
            self.look_around(&deed, &target),
            self.news(),
            async {
                match harm {
                    Some(harm) => harm.await.unwrap_or_default(),
                    None => self.is_harmful(&deed).await,
                }
            },
            self.whereabouts(&deed)
        );
        self.may_write(&deed, &place)?;
        let asked_at = Instant::now();
        let approved = self.ask_person(&deed, &place, request, is_harmful).await?;
        let person = asked_at.elapsed();
        let bubble = self.hand.bubble_areas().await.unwrap_or_default();
        self.overlay.show(Bubble::Working(describe(&deed)));
        let started = Instant::now();
        let guessed = target.guessed();
        let landed = target.spot().or_else(|| self.leaves_pointer_at(&deed));
        let before = settling.latest();
        let front = self.hand.work_screen().await.ok();
        let done = self.carry_out(deed.clone(), target).await?;
        let work = started.elapsed();
        *self.previous.lock().unwrap() = Some(deed.clone());
        let left = match landed {
            Some(spot) => self.pointer.lock().unwrap().replace(spot),
            None => None,
        };
        let ignored = Ignored {
            ours: self.ours(landed, left, bubble).await,
            motion: motion.await.unwrap_or_default(),
        };
        let effect = self.effect_of(&deed, landed);
        let settled = settling.wait(before.clone(), effect, ignored).await;
        self.arrive(&deed, origin.filter(|_| place.in_browser()))
            .await;
        let screen = started.elapsed() - work;
        // Tells what a slow step was waiting for.
        tracing::info!(?person, ?work, ?screen, "did it");
        // What came of it is on the other screen then, and not in these pictures.
        let moved = self.go_along(&deed, front).await;
        let done = match (&deed, guessed) {
            _ if let Some(moved) = moved => Done::Worked(format!("{done}. {moved}")),
            (Deed::Click { .. }, Some(spot)) => {
                self.check_click(&deed, spot, before, settled).await?
            }
            (Deed::Click { .. }, None) => self.check_found(&deed, before, settled).await?,
            _ => {
                self.check_rest(&deed, place.in_browser(), before, settled, done)
                    .await?
            }
        };
        let done = match approved {
            Some(subject) => self.note_approved(subject, &place, done).await,
            None => done,
        };
        Ok(match place.in_browser() {
            true => self.with_news(&deed, done).await,
            false => done,
        })
    }

    async fn carry_out(&self, deed: Deed, target: Target) -> Result<String> {
        match deed {
            Deed::Click { button, times, .. } => {
                let button = match button {
                    Button::Left => 1,
                    Button::Middle => 2,
                    Button::Right => 3,
                };
                let Target::Spot(Found { spot, node, .. }) = target else {
                    bail!("yer belli değil");
                };
                match node {
                    Some(node) if (button, times) == (1, 1) => {
                        self.hand.point(spot).await?;
                        self.finder.press(&node).await?;
                    }
                    _ => self.hand.click(spot, button, times).await?,
                }
            }
            Deed::SetSlider { value, .. } => {
                let Target::Slider(slider) = target else {
                    bail!("çubuk belli değil");
                };
                let reached = self.finder.slide(&slider, value).await?;
                return Ok(format!("çubuk şimdi %{:.0}", reached * 100.0));
            }
            Deed::SetSystem { setting, change } => return setting.change(change).await,
            Deed::SetMedia {
                command,
                percent,
                tab,
            } => {
                let media = self.browser.control_media(command, percent, tab.as_deref());
                return Ok(state_of(&media.await?));
            }
            Deed::Drag { from, to, .. } => {
                let (from, to) = (self.on_screen(from), self.on_screen(to));
                self.hand.drag(from, to).await?;
            }
            Deed::Scroll { at, down, steps } => {
                self.hand.scroll(self.on_screen(at), down, steps).await?;
                self.approved.lock().unwrap().page_scrolled();
            }
            Deed::FindWords { words } => {
                let front = self.hand.front_window().await?;
                if front.class != BROWSER_CLASS {
                    bail!(
                        "bu yalnızca Brave'de olur. Önce görüntüye baştan sona bak, aradığın orada olabilir. Yoksa scroll'a steps 8 verip ara"
                    );
                }
                let found = self.browser.find_words(&words).await?;
                self.approved.lock().unwrap().page_scrolled();
                let place = self.place_of(&found).await;
                return Ok(passages(&words, &found, place));
            }
            Deed::Type { text, .. } => {
                self.hand.write(&text).await?;
                *self.typed.lock().unwrap() = Some(text);
            }
            Deed::Fill { fields } => return self.fill(&fields).await,
            Deed::Press { keys, .. } => {
                self.hand.press(&keys).await?;
                if keys.iter().any(|key| key == "enter" || key == "return") {
                    self.typed.lock().unwrap().take();
                }
            }
            Deed::OpenApp { name } => {
                let opened = self.hand.open_app(&name).await?;
                // The window is there, but may still be empty.
                tokio::time::sleep(APP_FILLS).await;
                return Ok(format!("{opened} açıldı"));
            }
            Deed::MoveApp { name, to } => return self.move_app(&name, to).await,
            Deed::CloseApp { name, which } => return self.close_app(&name, which).await,
            Deed::OtherScreen { to } => return self.look_elsewhere(to).await,
            Deed::OpenAddress { address } => {
                self.browser.open(&address).await?;
                // Brave may be behind another window.
                self.hand.open_app("Brave").await?;
                let _ = self.browser.settle().await;
            }
            Deed::Frame { area, what, note } => self.frame(area, &what, &note).await,
            Deed::Sketch { area, what, parts } => return self.sketch(area, &what, &parts).await,
            Deed::Wait { seconds } => {
                tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
            }
            Deed::Aim { .. } | Deed::Finish { .. } => bail!("yapılacak bir şey değil"),
        }
        Ok("yapıldı".to_owned())
    }

    /// The middle of what was found, in thousandths of the screen.
    async fn place_of(&self, found: &FoundWords) -> Option<Point> {
        let area = self.overlay.locate(found.layout, found.area?).await.ok()?;
        let area = self.in_picture(area);
        let (x, y) = (area.x + area.width / 2.0, area.y + area.height / 2.0);
        Some((x * 1000.0, y * 1000.0))
    }

    /// Finds out where the deed will land, as far as that matters for it.
    async fn look_around(&self, deed: &Deed, target: &Target) -> Surroundings {
        let mut place = Surroundings::default();
        if !matches!(
            deed,
            Deed::Click { .. }
                | Deed::SetSlider { .. }
                | Deed::Type { .. }
                | Deed::Press { .. }
                | Deed::Scroll { .. }
        ) {
            return place;
        }
        place.front = self.hand.front_window().await.unwrap_or_default();
        if let Deed::Scroll { .. } = deed {
            return place;
        }
        place.typed = self.typed.lock().unwrap().clone();
        place.found = target.name();
        place.spot = target.spot();
        if place.front.class == BROWSER_CLASS {
            let asked = timeout(PAGE_ANSWERS, self.ask_page(target, &mut place)).await;
            if asked.is_err() {
                tracing::debug!("the page did not answer in time");
            }
        }
        place
    }

    async fn ask_page(&self, target: &Target, place: &mut Surroundings) {
        place.focus = self.browser.focus().await.ok();
        let (Target::Spot(Found { spot, .. }), Some(focus)) = (target, place.focus) else {
            return;
        };
        // Judged by what is really there, whatever it was taken for.
        if let Some(spot) = self.overlay.page_at(focus.layout, *spot).await {
            let found = self.browser.name_at(spot).await;
            place.is_nowhere = matches!(&found, Ok(Named { name: None, .. }));
            if let Ok(Named { name, row }) = found {
                (place.found, place.row) = (name, row);
            }
        }
    }

    pub(super) fn on_screen(&self, (x, y): Point) -> (f64, f64) {
        let screen = self.screen.area;
        (screen.x + x * screen.width, screen.y + y * screen.height)
    }
}
