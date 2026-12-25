//! Works on a request together with the model that watches the screen: it sees
//! the picture, moves, and sees what came of it, over one open connection.

use std::time::Duration;

use anyhow::{Result, anyhow};
use serde_json::json;
use tokio::time::{Instant, MissedTickBehavior, interval, sleep_until};

use super::doer::{Doer, Done};
use super::notes::Notes;
use super::queue::{Outcome, Queue, told};
use super::talk::{Talk, clean};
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

/// Sent with the picture after each step.
const NEXT: &str = "Ekranın şimdiki hâli bu. Sıradaki adımı at, istek tamamsa finish'i çağır.";
/// Sent when the model ends its turn without finishing the request.
const REMINDER: &str =
    "İstek tamamlandıysa finish'i çağır. Tamamlanmadıysa görüntüye bakıp sıradaki adımı at.";
const MAX_REMINDERS: u32 = 3;
/// Sent with an enlarged picture.
const CLOSER: &str = "Hedefin tam ortasının bu büyütülmüş görüntüdeki yerini aim ile ver. Hedef burada değilse aim çağırma, başka bir adım at.";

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
    queue: Queue,
    shown: Picture,
    /// The last picture was an enlarged one, and no other may come between.
    is_close: bool,
    talk: Talk,
    reminders: u32,
    active_at: Instant,
    /// Since when the model has had everything it needs for its next step.
    asked_at: Instant,
}

impl Watch {
    pub fn new(link: Link, screen: Screen, doer: Doer, notes: Notes) -> Self {
        if let Some(notes) = notes.recent() {
            link.mention(&notes);
        }
        Self {
            talk: Talk::new(notes, doer.consent.clone()),
            link,
            screen,
            doer,
            microphone: None,
            queue: Queue::default(),
            shown: Picture::default(),
            is_close: false,
            reminders: 0,
            active_at: Instant::now(),
            asked_at: Instant::now(),
        }
    }

    /// Returns the answer to a typed request, or the one that ended a conversation.
    pub async fn run(&mut self, wish: Wish<'_>) -> Result<Option<String>> {
        match wish {
            Wish::Typed(request) => {
                self.talk.hear(request);
                self.ask(request);
            }
            Wish::Spoken => {
                self.show_screen();
                self.microphone = Some(Microphone::open()?);
                self.show_listening();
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
            self.queue
                .start_next(&self.doer, &self.screen, &self.talk.request, self.asked_at);
            let patience = self.patience();
            tokio::select! {
                event = self.link.next() => {
                    if let Some(answer) = self.take_in(event?)? {
                        return Ok(Some(answer));
                    }
                }
                (call, outcome) = self.queue.finished() => {
                    self.follow_window().await;
                    self.report(&call, &outcome);
                }
                _ = pictures.tick() => self.show_screen(),
                sound = listen(&mut self.microphone) => self.hear(&sound?),
                () = until(self.talk.reply_ends()) => self.talk.take_reply(),
                () = sleep_until(patience), if !self.queue.is_running() => {
                    return match self.microphone {
                        Some(_) => Ok(self.talk.take_answer()),
                        None => Err(anyhow!("yapay zekâ sustu, bir daha dener misin?")),
                    };
                }
            }
        }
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

    /// Tells the model how it went, and shows what it looks like now.
    fn report(&mut self, call: &Call, outcome: &Outcome) {
        self.active_at = Instant::now();
        if let Err(reason) = outcome {
            tracing::warn!("deed failed: {reason}");
        }
        self.link.answer(call, &told(outcome));
        if !matches!(outcome, Ok(Done::Said(_))) {
            // They were planned for a step that did not happen.
            let skipped = Err("önceki adım olmadığı için yapılmadı".to_owned());
            for call in self.queue.clear() {
                self.link.answer(&call, &skipped);
            }
        }
        if let Ok(Done::Closeup { what, jpeg }) = outcome {
            self.link.ask(&format!("Aranan: {what}\n{CLOSER}"), jpeg);
            self.is_close = true;
            self.asked_at = Instant::now();
            return;
        }
        if !self.queue.is_busy() {
            // Repeated, because the model forgets the beginning of long tasks.
            self.ask(&format!("İstek: {}\n{NEXT}", self.talk.request.trim()));
        }
    }

    /// Returns the answer when a typed request ends with this event.
    fn take_in(&mut self, event: Event) -> Result<Option<String>> {
        self.active_at = Instant::now();
        self.is_close = false;
        match event {
            Event::Call(call) if call.name == "finish" => return self.finish(&call),
            Event::Call(call) => self.queue.add(call),
            Event::Cancelled(ids) => self.queue.cancel(&ids),
            Event::Heard(words) => {
                self.talk.hear(&words);
                self.asked_at = Instant::now();
                if self.queue.is_busy() {
                    self.overlay().update_asked(&self.talk.request);
                } else {
                    self.show_listening();
                }
            }
            Event::Said(words) => self.talk.say(&words),
            Event::TurnOver if self.queue.is_busy() => {}
            Event::TurnOver => return Ok(self.settle_turn()),
            Event::Ready => {}
        }
        Ok(None)
    }

    fn finish(&mut self, call: &Call) -> Result<Option<String>> {
        let Deed::Finish { answer } = Deed::read(call)? else {
            return Ok(None);
        };
        self.link.answer(call, &Ok("gösterildi".to_owned()));
        self.talk.take_said();
        Ok(self.answer(clean(&answer)))
    }

    /// The model stopped without an answer. What it says aloud is often half a
    /// sentence, or about something else, so it is asked for a proper one first.
    fn settle_turn(&mut self) -> Option<String> {
        let said = self.talk.take_said();
        // Nothing may have been asked for yet.
        if self.microphone.is_some() && !(said.is_empty() && self.queue.has_begun()) {
            return (!said.is_empty()).then(|| self.answer(said)).flatten();
        }
        self.reminders += 1;
        if self.reminders > MAX_REMINDERS {
            return self.answer(match said.is_empty() {
                true => "Buna bir cevap bulamadım.".to_owned(),
                false => said,
            });
        }
        self.ask(REMINDER);
        None
    }

    fn ask(&mut self, text: &str) {
        self.shown = self.screen.latest();
        self.link.ask(text, &self.shown);
        self.asked_at = Instant::now();
    }

    /// Ends a typed request. A conversation goes on.
    fn answer(&mut self, answer: String) -> Option<String> {
        self.queue.start_over();
        self.reminders = 0;
        self.talk.answer(&answer);
        if self.microphone.is_none() {
            return Some(answer);
        }
        // The person may want to hear what they asked for.
        tell(&self.doer.browser, "media.unhush");
        self.overlay().show(Bubble::Listening { said: answer });
        None
    }

    fn hear(&self, sound: &[u8]) {
        self.link.play(sound);
        self.overlay().hear(loudness(sound));
    }

    fn show_listening(&self) {
        let said = String::new();
        self.overlay()
            .show_asked(&self.talk.request, Bubble::Listening { said });
    }

    fn show_screen(&mut self) {
        let latest = self.screen.latest();
        if latest != self.shown && !self.is_close {
            self.link.show(&latest);
            self.shown = latest;
        }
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

/// Waits forever when there is no such moment.
async fn until(moment: Option<Instant>) {
    match moment {
        Some(moment) => sleep_until(moment).await,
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
