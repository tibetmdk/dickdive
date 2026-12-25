//! Carries out what the live model wants done, with the real mouse and keyboard.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, bail, ensure};
use tokio::time::{Instant, timeout};

use super::aiming::{Aimed, Target, Waiting};
use super::caution::{Surroundings, question};
use super::consent::Consent;
use super::scope::unasked;
use crate::aim::{Finder, Found};
use crate::browser::{BrowserLink, Media, Rect};
use crate::live::{Button, Deed, Point};
use crate::senses::{EFFECT_STARTS, Picture, Settling};
use crate::shell::{BROWSER_CLASS, Bubble, Hand, Overlay, WorkScreen};

/// A page that takes longer to answer is acted on without its opinion.
const PAGE_ANSWERS: Duration = Duration::from_millis(400);
const APP_FILLS: Duration = Duration::from_millis(400);
/// A message that was sent, or a page that was asked for, takes longer to show.
const ENTER_SHOWS: Duration = Duration::from_millis(600);
/// Until then the question can still be seen in pictures.
const QUESTION_LEAVES: Duration = Duration::from_millis(300);

/// What came of a deed.
#[derive(Debug, Clone, PartialEq)]
pub enum Done {
    Said(String),
    /// Not settled yet: the model has to look at this enlarged picture first.
    Closeup {
        told: &'static str,
        ask: String,
        jpeg: Vec<u8>,
    },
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
    pub overlay: Overlay,
    pub hand: Hand,
    pub consent: Consent,
    /// Where the pictures the model sees were taken.
    pub screen: WorkScreen,
    /// Typed, but not sent yet.
    pub typed: Arc<Mutex<Option<String>>>,
    pub previous: Arc<Mutex<Option<Deed>>>,
}

impl Doer {
    /// Does one thing and waits until its effect can be seen.
    pub async fn perform(self, deed: Deed, request: &str, settling: Settling) -> Result<Done> {
        let (deed, target) = match self.take_aim(deed).await? {
            Aimed::At(deed, target) => (deed, target),
            Aimed::Unsure(done) => return Ok(done),
        };
        let place = self.look_around(&deed, &target).await;
        if let Deed::Type { .. } = deed {
            // The model is quick to try again before the first try can be seen.
            ensure!(
                self.previous.lock().unwrap().as_ref() != Some(&deed),
                "bu zaten yazıldı, görüntüyü kontrol et"
            );
            ensure!(
                !place.front.class.is_empty(),
                "yazıyı alacak bir pencere yok, önce aç ya da tıkla"
            );
            ensure!(
                !place.wants_password(),
                "burası şifre alanı, kişi kendisi yazmalı"
            );
        }
        let asked_at = Instant::now();
        let question =
            question(&deed, &place).or_else(|| unasked(&deed, place.found.as_deref(), request));
        if let Some(question) = question {
            self.overlay.show(Bubble::Question(question));
            if !self.consent.wait().await {
                self.overlay.show(Bubble::Working(String::new()));
                tokio::time::sleep(QUESTION_LEAVES).await;
                bail!("kişi buna izin vermedi, vazgeç");
            }
        }
        let person = asked_at.elapsed();
        let bubble = self.hand.bubble_areas().await.unwrap_or_default();
        self.overlay.show(Bubble::Working(describe(&deed)));
        let started = Instant::now();
        let (landed, guessed) = (target.spot(), target.guessed());
        let before = settling.latest();
        let done = self.carry_out(deed.clone(), target).await?;
        let work = started.elapsed();
        *self.previous.lock().unwrap() = Some(deed.clone());
        let effect_starts = if presses_enter(&deed) {
            ENTER_SHOWS
        } else {
            EFFECT_STARTS
        };
        let after = settling.wait(effect_starts).await;
        let screen = started.elapsed() - work;
        // Tells what a slow step was waiting for.
        tracing::info!(?person, ?work, ?screen, "did it");
        match guessed {
            Some(spot) => self.check_click(deed, spot, before, after, bubble).await,
            None => {
                if let Some(spot) = landed {
                    self.pointer.lock().unwrap().replace(spot);
                }
                Ok(Done::Said(done))
            }
        }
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
            }
            Deed::Type { text } => {
                self.hand.write(&text).await?;
                *self.typed.lock().unwrap() = Some(text);
            }
            Deed::Press { keys, .. } => {
                self.hand.press(&keys).await?;
                if has_enter(&keys) {
                    self.typed.lock().unwrap().take();
                }
            }
            Deed::OpenApp { name } => {
                let opened = self.hand.open_app(&name).await?;
                // The window is there, but may still be empty.
                tokio::time::sleep(APP_FILLS).await;
                return Ok(format!("{opened} açıldı"));
            }
            Deed::OpenAddress { address } => {
                self.browser.open(&address).await?;
                // Brave may be behind another window.
                self.hand.open_app("Brave").await?;
                let _ = self.browser.settle().await;
            }
            Deed::Draw { at, size, note } => {
                let ((x, y), (width, height)) = (self.on_screen(at), self.sized(size));
                let area = Rect {
                    x,
                    y,
                    width,
                    height,
                };
                self.overlay.draw(area, &note);
            }
            Deed::Wait { seconds } => {
                tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
            }
            Deed::Aim { .. } | Deed::Finish { .. } => bail!("yapılacak bir şey değil"),
        }
        Ok("yapıldı".to_owned())
    }

    /// Finds out where the deed will land, as far as that matters for it.
    async fn look_around(&self, deed: &Deed, target: &Target) -> Surroundings {
        let mut place = Surroundings::default();
        if !matches!(
            deed,
            Deed::Click { .. } | Deed::SetSlider { .. } | Deed::Type { .. } | Deed::Press { .. }
        ) {
            return place;
        }
        place.front = self.hand.front_window().await.unwrap_or_default();
        place.typed = self.typed.lock().unwrap().clone();
        place.found = target.name();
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
            place.found = self.browser.name_at(spot).await.ok().flatten();
        }
    }

    pub(super) fn on_screen(&self, at: Point) -> (f64, f64) {
        let (width, height) = self.sized(at);
        (self.screen.area.x + width, self.screen.area.y + height)
    }

    fn sized(&self, (width, height): Point) -> (f64, f64) {
        (
            width * self.screen.area.width,
            height * self.screen.area.height,
        )
    }
}

pub(super) fn presses_enter(deed: &Deed) -> bool {
    matches!(deed, Deed::Press { keys, .. } if has_enter(keys))
}

fn has_enter(keys: &[String]) -> bool {
    keys.iter().any(|key| key == "enter" || key == "return")
}

fn state_of(media: &Media) -> String {
    let playing = if media.paused { "duruyor" } else { "çalıyor" };
    let sound = match media.muted {
        true => "sessiz".to_owned(),
        false => format!("sesi %{:.0}", media.percent),
    };
    format!("“{}” {playing}, {sound}", media.title)
}

/// What the bubble says while it happens.
fn describe(deed: &Deed) -> String {
    match deed {
        Deed::Click { what, .. } => format!("Tıklıyorum: {what}"),
        Deed::SetSlider { what, value, .. } => format!("{what}: %{:.0}", value * 100.0),
        Deed::SetSystem { setting, .. } => format!("{} ayarlanıyor", setting.name()),
        Deed::SetMedia { .. } => "Videoyu ayarlıyorum".to_owned(),
        Deed::Drag { what, .. } => format!("Sürüklüyorum: {what}"),
        Deed::Scroll { down: true, .. } => "Aşağı kaydırıyorum".to_owned(),
        Deed::Scroll { .. } => "Yukarı kaydırıyorum".to_owned(),
        Deed::Type { text } => format!("Yazıyorum: {text}"),
        Deed::Press { keys, .. } => format!("Basıyorum: {}", keys.join("+")),
        Deed::OpenApp { name } => format!("{name} açılıyor"),
        Deed::OpenAddress { address } => format!("Açıyorum: {address}"),
        Deed::Draw { note, .. } => note.clone(),
        Deed::Aim { .. } | Deed::Wait { .. } | Deed::Finish { .. } => "Bekliyorum…".to_owned(),
    }
}
