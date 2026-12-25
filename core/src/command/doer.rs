//! Carries out what the live model wants done, with the real mouse and keyboard.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, bail, ensure};
use tokio::time::{Instant, timeout};

use super::aiming::{Aimed, Target, Waiting};
use super::caution::{Surroundings, question};
use super::click::question_about_click;
use super::consent::{Answer, Consent};
use super::describe::{describe, passages, state_of};
use super::scope::unasked;
use super::sight::Elsewhere;
use crate::aim::{Finder, Found};
use crate::browser::{BrowserLink, Rect};
use crate::live::{Button, Deed, Point};
use crate::senses::{Ignored, Picture, Settling};
use crate::shell::{BROWSER_CLASS, Bubble, Hand, Overlay, WorkScreen};

/// A page that takes longer to answer is acted on without its opinion.
const PAGE_ANSWERS: Duration = Duration::from_millis(400);
const APP_FILLS: Duration = Duration::from_millis(400);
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
    /// The model was asked what comes of a click that may be hard to undo.
    pub is_explained: Arc<AtomicBool>,
    /// Set while it looks at another screen than the one being worked on.
    pub elsewhere: Arc<Mutex<Option<Elsewhere>>>,
}

impl Doer {
    /// Does one thing and waits until its effect can be seen.
    pub async fn perform(self, deed: Deed, request: &str, mut settling: Settling) -> Result<Done> {
        if let Deed::Click {
            what, effect: None, ..
        } = &deed
            && question_about_click(what, None, None).is_some()
        {
            // The button may only say "At". The person has to know what that does.
            ensure!(
                self.is_explained.swap(true, Ordering::Relaxed),
                "henüz tıklanmadı: bunu geri almak zor olabilir. Ekranda yazana bak, kime ne olacağını effect alanına yazıp yeniden çağır"
            );
        }
        let pointer = *self.pointer.lock().unwrap();
        let motion = settling.learn(self.ours(pointer, None, Vec::new()).await);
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
            self.is_explained.store(false, Ordering::Relaxed);
            let answer = self.consent.wait().await;
            if answer != Answer::Yes {
                self.overlay.show(Bubble::Working(String::new()));
                tokio::time::sleep(QUESTION_LEAVES).await;
            }
            match answer {
                Answer::Yes => {}
                Answer::No => bail!("kişi buna izin vermedi, vazgeç"),
                Answer::Instead(wish) => {
                    bail!("yapılmadı, kişi bunun yerine şunu istedi: “{wish}”")
                }
            }
        }
        let person = asked_at.elapsed();
        let bubble = self.hand.bubble_areas().await.unwrap_or_default();
        self.overlay.show(Bubble::Working(describe(&deed)));
        let started = Instant::now();
        let guessed = target.guessed();
        let landed = target.spot().or_else(|| self.leaves_pointer_at(&deed));
        let before = settling.latest();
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
        let screen = started.elapsed() - work;
        // Tells what a slow step was waiting for.
        tracing::info!(?person, ?work, ?screen, "did it");
        match guessed {
            Some(spot) => self.check_click(deed, spot, before, settled).await,
            None => self.check_scroll(&deed, before, settled, done).await,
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
            Deed::FindWords { words } => {
                let front = self.hand.front_window().await?;
                ensure!(
                    front.class == BROWSER_CLASS,
                    "bu yalnızca Brave'de olur, burada kaydırarak ara"
                );
                return Ok(passages(&words, &self.browser.find_words(&words).await?));
            }
            Deed::Type { text } => {
                self.hand.write(&text).await?;
                *self.typed.lock().unwrap() = Some(text);
            }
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
            Deed::OtherScreen => {
                self.look_elsewhere().await?;
                return Ok("öteki ekran gösteriliyor".to_owned());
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
