//! Works on a request together with the model that watches the screen: it sees
//! the picture, moves, and sees what came of it, over one open connection.

use std::collections::VecDeque;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use futures_util::future::BoxFuture;
use serde_json::json;
use tokio::time::{Instant, MissedTickBehavior, interval, sleep_until};

use super::doer::Doer;
use crate::browser::BrowserLink;
use crate::live::{Call, Deed, Event, Link};
use crate::senses::{Microphone, Picture, Screen, loudness};
use crate::shell::{Bubble, Overlay};

/// The model takes no more pictures than this.
const BETWEEN_PICTURES: Duration = Duration::from_secs(1);
/// A model that says nothing for this long will not say anything any more.
const SILENCE: Duration = Duration::from_secs(20);
/// A conversation ends when nothing was said or done for this long.
const LULL: Duration = Duration::from_secs(15);
/// An answer stays in the bubble at least this long.
const READING: Duration = Duration::from_secs(5);
/// More than any sensible request takes.
const MAX_DEEDS: u32 = 40;

/// Sent when the model ends its turn without finishing the request.
const REMINDER: &str =
    "İstek tamamlandıysa finish'i çağır. Tamamlanmadıysa görüntüye bakıp sıradaki adımı at.";
const MAX_REMINDERS: u32 = 3;

type Outcome = Result<String, String>;

/// How the person takes part.
pub enum Wish<'a> {
    Typed(&'a str),
    Spoken,
}

pub struct Watch {
    link: Link,
    screen: Screen,
    doer: Doer,
    microphone: Option<Microphone>,
    waiting: VecDeque<Call>,
    running: Option<BoxFuture<'static, (Call, Outcome)>>,
    shown: Picture,
    /// What the person said, and what the model did, since the last answer.
    heard: String,
    said: String,
    answered_at: Option<Instant>,
    deeds: u32,
    reminders: u32,
    active_at: Instant,
    /// Allows going on with this conversation later.
    pub handle: Option<String>,
}

impl Watch {
    pub fn new(link: Link, screen: Screen, doer: Doer) -> Self {
        Self {
            link,
            screen,
            doer,
            microphone: None,
            waiting: VecDeque::new(),
            running: None,
            shown: Picture::default(),
            heard: String::new(),
            said: String::new(),
            answered_at: None,
            deeds: 0,
            reminders: 0,
            active_at: Instant::now(),
            handle: None,
        }
    }

    /// Returns the answer to a typed request, or nothing after a conversation.
    pub async fn run(&mut self, wish: Wish<'_>) -> Result<Option<String>> {
        match wish {
            Wish::Typed(request) => {
                self.shown = self.screen.latest();
                self.link.ask(request, &self.shown);
            }
            Wish::Spoken => {
                self.show_screen();
                self.microphone = Some(Microphone::open()?);
                self.overlay().show(Bubble::Listening {
                    words: String::new(),
                    level: 0.0,
                });
                tell(&self.doer.browser, "media.hush");
            }
        }
        let result = self.follow().await;
        if self.microphone.is_some() {
            tell(&self.doer.browser, "media.unhush");
        }
        result
    }

    async fn follow(&mut self) -> Result<Option<String>> {
        let mut pictures = interval(BETWEEN_PICTURES);
        pictures.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            self.start_next();
            let patience = self.patience();
            tokio::select! {
                event = self.link.next() => {
                    if let Some(answer) = self.take_in(event?)? {
                        return Ok(Some(answer));
                    }
                }
                (call, outcome) = finished(&mut self.running) => {
                    self.follow_window().await;
                    self.report(&call, &outcome);
                }
                _ = pictures.tick() => self.show_screen(),
                sound = listen(&mut self.microphone) => self.hear(&sound?),
                () = sleep_until(patience), if self.running.is_none() => {
                    return match self.microphone {
                        Some(_) => Ok(None),
                        None => Err(anyhow!("yapay zekâ sustu, bir daha dener misin?")),
                    };
                }
            }
        }
    }

    /// Starts the next thing to do. One is done after the other.
    fn start_next(&mut self) {
        if self.running.is_some() {
            return;
        }
        let Some(call) = self.waiting.pop_front() else {
            return;
        };
        self.deeds += 1;
        tracing::info!(name = call.name, "doing");
        let doer = self.doer.clone();
        let settling = self.screen.settling();
        let is_too_much = self.deeds > MAX_DEEDS;
        self.running = Some(Box::pin(async move {
            let outcome = async {
                if is_too_much {
                    bail!("bu istek için çok fazla adım atıldı, finish ile bitir");
                }
                doer.perform(Deed::read(&call)?, settling).await
            };
            let outcome = outcome.await.map_err(|error| format!("{error:#}"));
            (call, outcome)
        }));
    }

    /// Looks at another screen when the work has moved there.
    async fn follow_window(&mut self) {
        let Ok(now) = self.doer.hand.work_screen().await else {
            return;
        };
        if now == self.doer.screen {
            return;
        }
        match Screen::watch(&now).await {
            Ok(screen) => (self.screen, self.doer.screen) = (screen, now),
            Err(error) => tracing::warn!("cannot look at the other screen: {error:#}"),
        }
    }

    /// Tells the model how it went, after showing what it looks like now.
    fn report(&mut self, call: &Call, outcome: &Outcome) {
        self.running = None;
        self.active_at = Instant::now();
        self.shown = self.screen.latest();
        self.link.answer(call, outcome, Some(&self.shown));
        if let Err(reason) = outcome {
            tracing::warn!("deed failed: {reason}");
            // They were planned for a step that did not happen.
            let skipped = Err("önceki adım olmadığı için yapılmadı".to_owned());
            for call in self.waiting.drain(..) {
                self.link.answer(&call, &skipped, None);
            }
        }
    }

    /// Returns the answer when a typed request ends with this event.
    fn take_in(&mut self, event: Event) -> Result<Option<String>> {
        self.active_at = Instant::now();
        match event {
            Event::Call(call) if call.name == "finish" => return self.finish(&call),
            Event::Call(call) => self.waiting.push_back(call),
            Event::Cancelled(ids) => self.waiting.retain(|call| !ids.contains(&call.id)),
            Event::Heard(words) => self.understand(&words),
            Event::Said(words) => self.said.push_str(&words),
            Event::Resumable(handle) => self.handle = Some(handle),
            Event::TurnOver if self.is_busy() => {}
            Event::TurnOver => return Ok(self.settle_turn()),
            Event::Ready => {}
        }
        Ok(None)
    }

    fn finish(&mut self, call: &Call) -> Result<Option<String>> {
        let Deed::Finish { answer } = Deed::read(call)? else {
            return Ok(None);
        };
        self.link.answer(call, &Ok("gösterildi".to_owned()), None);
        self.said.clear();
        Ok(self.answer(clean(&answer)))
    }

    /// The model stopped without an answer. What it says aloud is often half a
    /// sentence, or about something else, so it is asked for a proper one first.
    fn settle_turn(&mut self) -> Option<String> {
        let said = std::mem::take(&mut self.said).trim().to_owned();
        if self.microphone.is_some() {
            return (!said.is_empty()).then(|| self.answer(said)).flatten();
        }
        self.reminders += 1;
        if self.reminders > MAX_REMINDERS {
            return self.answer(match said.is_empty() {
                true => "Buna bir cevap bulamadım.".to_owned(),
                false => said,
            });
        }
        self.shown = self.screen.latest();
        self.link.ask(REMINDER, &self.shown);
        None
    }

    /// Ends a typed request. A conversation goes on.
    fn answer(&mut self, answer: String) -> Option<String> {
        self.deeds = 0;
        if self.microphone.is_none() {
            return Some(answer);
        }
        // The person may want to hear what they asked for.
        tell(&self.doer.browser, "media.unhush");
        self.overlay().show(Bubble::Answer(answer));
        self.answered_at = Some(Instant::now());
        self.heard.clear();
        None
    }

    fn understand(&mut self, words: &str) {
        if self.answered_at.take().is_some() {
            self.heard.clear();
        }
        self.heard.push_str(words);
        if self.doer.consent.settle(&self.heard) {
            self.heard.clear();
        }
    }

    fn hear(&mut self, sound: &[u8]) {
        self.link.play(sound);
        let is_reading = self.answered_at.is_some_and(|at| at.elapsed() < READING);
        if self.is_busy() || is_reading {
            return;
        }
        self.overlay().show(Bubble::Listening {
            words: self.heard.trim().to_owned(),
            level: loudness(sound),
        });
    }

    fn show_screen(&mut self) {
        let latest = self.screen.latest();
        if latest != self.shown {
            self.link.show(&latest);
            self.shown = latest;
        }
    }

    fn is_busy(&self) -> bool {
        self.running.is_some() || !self.waiting.is_empty()
    }

    fn patience(&self) -> Instant {
        let limit = match self.microphone {
            Some(_) => LULL,
            None => SILENCE,
        };
        self.active_at + limit
    }

    fn overlay(&self) -> &Overlay {
        &self.doer.overlay
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        // An open question is not to be answered any more.
        self.doer.consent.give(false);
    }
}

/// Now and then marks meant for the model itself slip into an answer, and what
/// follows them makes no sense.
fn clean(answer: &str) -> String {
    answer
        .split("<ctrl")
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Waits forever when nothing is being done.
async fn finished(running: &mut Option<BoxFuture<'static, (Call, Outcome)>>) -> (Call, Outcome) {
    match running {
        Some(running) => running.await,
        None => std::future::pending().await,
    }
}

/// Waits forever without a microphone.
async fn listen(microphone: &mut Option<Microphone>) -> Result<Vec<u8>> {
    match microphone {
        Some(microphone) => microphone.listen().await,
        None => std::future::pending().await,
    }
}

/// The browser may not be there, so nothing waits for it.
pub fn tell(browser: &BrowserLink, method: &'static str) {
    let browser = browser.clone();
    tokio::spawn(async move { browser.perform(method, json!({})).await });
}
