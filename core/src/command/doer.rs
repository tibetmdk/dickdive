//! Carries out what the live model wants done, with the real mouse and keyboard.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, bail, ensure};
use tokio::time::{Instant, timeout};

use super::caution::{Surroundings, question};
use super::consent::Consent;
use crate::browser::{BrowserLink, Rect};
use crate::live::{Button, Deed, Point};
use crate::senses::Settling;
use crate::shell::{BROWSER_CLASS, Bubble, Hand, Overlay, WorkScreen};

/// A page that takes longer to answer is acted on without its opinion.
const PAGE_ANSWERS: Duration = Duration::from_millis(400);
const APP_FILLS: Duration = Duration::from_millis(400);

#[derive(Clone)]
pub struct Doer {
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
    pub async fn perform(self, deed: Deed, settling: Settling) -> Result<String> {
        let place = self.look_around(&deed).await;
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
        if let Some(question) = question(&deed, &place) {
            self.overlay.show(Bubble::Question(question));
            ensure!(self.consent.wait().await, "kişi buna izin vermedi, vazgeç");
        }
        let person = asked_at.elapsed();
        self.overlay.show(Bubble::Working(describe(&deed)));
        let started = Instant::now();
        let done = self.carry_out(deed.clone()).await?;
        let work = started.elapsed();
        *self.previous.lock().unwrap() = Some(deed);
        settling.wait().await;
        let screen = started.elapsed() - work;
        // Tells what a slow step was waiting for.
        tracing::info!(?person, ?work, ?screen, "did it");
        Ok(done)
    }

    async fn carry_out(&self, deed: Deed) -> Result<String> {
        match deed {
            Deed::Click {
                at, button, times, ..
            } => {
                let button = match button {
                    Button::Left => 1,
                    Button::Middle => 2,
                    Button::Right => 3,
                };
                self.hand.click(self.on_screen(at), button, times).await?;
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
            Deed::Finish { .. } => bail!("yapılacak bir şey değil"),
        }
        Ok("yapıldı".to_owned())
    }

    /// Finds out where the deed will land, as far as that matters for it.
    async fn look_around(&self, deed: &Deed) -> Surroundings {
        let mut place = Surroundings::default();
        if !matches!(
            deed,
            Deed::Click { .. } | Deed::Type { .. } | Deed::Press { .. }
        ) {
            return place;
        }
        place.front = self.hand.front_window().await.unwrap_or_default();
        place.typed = self.typed.lock().unwrap().clone();
        if place.front.class == BROWSER_CLASS {
            let asked = timeout(PAGE_ANSWERS, self.ask_page(deed, &mut place)).await;
            if asked.is_err() {
                tracing::debug!("the page did not answer in time");
            }
        }
        place
    }

    async fn ask_page(&self, deed: &Deed, place: &mut Surroundings) {
        place.focus = self.browser.focus().await.ok();
        let (Deed::Click { at, .. }, Some(focus)) = (deed, place.focus) else {
            return;
        };
        let at = self.on_screen(*at);
        if let Some(spot) = self.overlay.page_at(focus.layout, at).await {
            place.found = self.browser.name_at(spot).await.ok().flatten();
        }
    }

    fn on_screen(&self, at: Point) -> (f64, f64) {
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

/// What the bubble says while it happens.
fn describe(deed: &Deed) -> String {
    match deed {
        Deed::Click { what, .. } => format!("Tıklıyorum: {what}"),
        Deed::Drag { what, .. } => format!("Sürüklüyorum: {what}"),
        Deed::Scroll { down: true, .. } => "Aşağı kaydırıyorum".to_owned(),
        Deed::Scroll { .. } => "Yukarı kaydırıyorum".to_owned(),
        Deed::Type { text } => format!("Yazıyorum: {text}"),
        Deed::Press { keys, .. } => format!("Basıyorum: {}", keys.join("+")),
        Deed::OpenApp { name } => format!("{name} açılıyor"),
        Deed::OpenAddress { address } => format!("Açıyorum: {address}"),
        Deed::Draw { note, .. } => note.clone(),
        Deed::Wait { .. } | Deed::Finish { .. } => "Bekliyorum…".to_owned(),
    }
}
