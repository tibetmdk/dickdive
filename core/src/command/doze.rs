//! A conversation lasts until the person ends it. When nothing goes on it dozes:
//! it still hears, but does not look at the screen, and the model starts afresh.

use super::live::connect;
use super::screens::{Screens, introduce};
use super::waiting::tell;
use super::watch::Watch;
use crate::senses::loudness;

/// Somebody speaks up, close to the microphone.
const SPEAKING: f64 = 0.12;
/// This many bits of sound in a row are more than a key being pressed.
const LASTS: u32 = 3;

const UNANSWERED: &str = "Buna cevap gelmedi, bir daha söyler misin?";

impl Watch {
    /// Nothing was said or done for a while. Returns whether it goes on listening.
    pub(super) async fn doze(&mut self) -> bool {
        // Nobody else could tell what is said to somebody else.
        if !self.ear.judge.is_set_up() {
            return false;
        }
        if self.queue.has_begun() {
            self.answer(UNANSWERED.to_owned());
        } else {
            self.talk.forget();
        }
        tracing::info!("dozing");
        self.is_dozing = true;
        self.ear.grow_wary();
        self.hush(false);
        self.sight.rest();
        if std::mem::take(&mut self.has_heard) {
            self.refresh().await;
        }
        true
    }

    /// Looks at the screen again, which may have changed since.
    pub(super) async fn wake(&mut self) {
        if !std::mem::take(&mut self.is_dozing) {
            return;
        }
        let started = tokio::time::Instant::now();
        self.stir();
        if let Ok(screens) = self.doer.hand.screens().await
            && let Some(main) = screens.into_iter().next()
        {
            *self.doer.screens.lock().unwrap() = Screens::new(main.clone());
            self.doer.screen = main;
        }
        self.sight.wake(&self.doer.screen, &self.doer.hand).await;
        self.show_screen().await;
        tracing::info!(elapsed = ?started.elapsed(), "awake");
    }

    /// Passes a bit of sound on. Speech ends the doze before the words are known,
    /// so that the model has seen the screen by then.
    pub(super) async fn hear(&mut self, sound: &[u8]) {
        self.link.play(sound);
        let loudness = loudness(sound);
        self.overlay().hear(loudness);
        self.loud = match loudness >= SPEAKING {
            true => self.loud + 1,
            false => 0,
        };
        if self.loud >= LASTS {
            self.wake().await;
        }
    }

    /// Silences what plays in the browser while the person speaks, or no more.
    pub(super) fn hush(&mut self, is_hushed: bool) {
        if std::mem::replace(&mut self.is_hushed, is_hushed) != is_hushed {
            let method = if is_hushed {
                "media.hush"
            } else {
                "media.unhush"
            };
            tell(&self.doer.browser, method);
        }
    }

    /// A long memory makes every step slower, and a connection does not last for
    /// ever. What is said meanwhile waits in the microphone.
    async fn refresh(&mut self) {
        match connect(self.doer.hand.clone()).await {
            Ok(link) => {
                self.link = link;
                self.has_called = false;
                self.talk.take_said();
                self.acquaint().await;
            }
            Err(error) => tracing::warn!("keeping the old connection: {error:#}"),
        }
    }

    /// Tells a new model what it cannot know.
    pub(super) async fn acquaint(&mut self) {
        let hand = self.doer.hand.clone();
        // Names are easily misheard. These are likely to be meant.
        match hand.running_apps().await {
            Ok(apps) if !apps.is_empty() => self.link.mention(&format!(
                "Açık uygulamalar: {}. Kişinin söylediği ad bunlardan birine benziyorsa onu kastediyordur.",
                apps.join(", ")
            )),
            _ => {}
        }
        if let Some(desk) = introduce(&hand.screens().await.unwrap_or_default()) {
            self.link.mention(&desk);
        }
        if let Some(earlier) = self.talk.earlier_requests() {
            self.link.mention(&earlier);
        }
    }
}
