//! Works on a request together with the model that watches the screen: it sees
//! the picture, moves, and sees what came of it, over one open connection.

use std::time::Duration;

use anyhow::{Result, anyhow};
use tokio::time::{Instant, MissedTickBehavior, interval, sleep_until};

use super::doer::{Doer, Done};
use super::notes::Notes;
use super::progress::{is_all_done, next};
use super::queue::{Outcome, Queue, told};
use super::sight::Sight;
use super::talk::{Talk, Wish, clean};
use super::waiting::{listen, tell, until};
use crate::live::{Call, Deed, Event, Link};
use crate::senses::{Microphone, Screen, loudness};
use crate::shell::{Bubble, Overlay};

/// The model takes no more pictures than this.
const BETWEEN_PICTURES: Duration = Duration::from_secs(1);
/// A model that says nothing for this long will not say anything any more.
const SILENCE: Duration = Duration::from_secs(20);
/// A conversation ends when nothing was said or done for this long.
const LULL: Duration = Duration::from_secs(15);

/// Sent when the model ends its turn without finishing the request.
const REMINDER: &str =
    "İstek tamamlandıysa finish'i çağır. Tamamlanmadıysa görüntüye bakıp sıradaki adımı at.";
const MAX_REMINDERS: u32 = 3;

pub struct Watch {
    pub(super) link: Link,
    /// When it had to be made again.
    pub(super) relinked_at: Option<Instant>,
    sight: Sight,
    pub(super) doer: Doer,
    pub(super) microphone: Option<Microphone>,
    pub(super) queue: Queue,
    /// The last picture was an enlarged one, and no other may come between.
    pub(super) is_close: bool,
    /// The person has answered a question, and what it was about is not done yet.
    is_answered: bool,
    /// The current turn of the model had a call in it, so its end means nothing.
    pub(super) has_called: bool,
    /// It was asked whether really everything is done.
    is_checked: bool,
    pub(super) talk: Talk,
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
            relinked_at: None,
            sight: Sight::new(screen),
            doer,
            microphone: None,
            queue: Queue::default(),
            is_close: false,
            is_answered: false,
            has_called: false,
            is_checked: false,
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
                self.ask(request).await;
            }
            Wish::Spoken(microphone) => {
                self.show_screen().await;
                self.microphone = Some(microphone);
            }
        }
        self.follow().await
    }

    async fn follow(&mut self) -> Result<Option<String>> {
        let mut pictures = interval(BETWEEN_PICTURES);
        pictures.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let request = &self.talk.request;
            self.queue
                .start_next(&self.doer, &self.sight, request, self.asked_at)
                .await;
            let patience = self.patience();
            tokio::select! {
                event = self.link.next() => match event {
                    Ok(event) => if let Some(answer) = self.take_in(event).await? {
                        return Ok(Some(answer));
                    },
                    Err(reason) => self.relink(reason).await?,
                },
                (call, outcome) = self.queue.finished() => {
                    self.sight.follow(&mut self.doer).await;
                    self.report(&call, &outcome).await;
                }
                _ = pictures.tick() => self.show_screen().await,
                sound = listen(&mut self.microphone) => self.hear(&sound?),
                () = until(self.talk.reply_ends()) => self.is_answered |= self.talk.take_reply(),
                () = sleep_until(patience), if !self.queue.is_running() => {
                    return match self.microphone {
                        Some(_) => Ok(self.talk.take_answer()),
                        None => Err(anyhow!("yapay zekâ sustu, bir daha dener misin?")),
                    };
                }
            }
        }
    }

    /// Tells the model how it went, and shows what it looks like now.
    async fn report(&mut self, call: &Call, outcome: &Outcome) {
        self.active_at = Instant::now();
        self.is_answered = false;
        if let Err(reason) = outcome {
            tracing::warn!("deed failed: {reason}");
        }
        // A model that was connected since does not know about the call.
        if !self.queue.take_disowned() {
            self.link.answer(call, &told(outcome));
        }
        if !matches!(outcome, Ok(Done::Said(_))) {
            // They were planned for a step that did not happen.
            let skipped = Err("önceki adım olmadığı için yapılmadı".to_owned());
            for call in self.queue.clear() {
                self.link.answer(&call, &skipped);
            }
        }
        if let Ok(Done::Closeup { ask, jpeg, .. }) = outcome {
            self.link.ask(ask, jpeg);
            self.is_close = true;
            self.asked_at = Instant::now();
            return;
        }
        if !self.queue.is_busy() {
            self.ask(&next(&self.talk.request, call, outcome)).await;
        }
    }

    /// Returns the answer when a typed request ends with this event.
    async fn take_in(&mut self, event: Event) -> Result<Option<String>> {
        self.active_at = Instant::now();
        self.is_close = false;
        // The model takes the person's yes or no for a new request.
        let is_for_us = self.is_answered || self.doer.consent.is_awaited();
        match event {
            Event::Call(call) if is_for_us => {
                let reason = "kişi programın sorusunu cevaplıyordu, bunu yapma".to_owned();
                self.link.answer(&call, &Err(reason));
            }
            Event::Said(_) | Event::TurnOver if is_for_us => {}
            // The end of a turn may come after its call was already carried out.
            Event::TurnOver if std::mem::take(&mut self.has_called) => {}
            Event::Call(call) if call.name == "finish" => return self.finish(&call).await,
            Event::Call(call) => {
                self.has_called = true;
                self.queue.add(call);
            }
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
            Event::Said(words) => {
                self.has_called = false;
                self.talk.say(&words);
            }
            Event::TurnOver if self.queue.is_busy() => {}
            Event::TurnOver => return Ok(self.settle_turn().await),
            Event::Ready => {}
        }
        Ok(None)
    }

    async fn finish(&mut self, call: &Call) -> Result<Option<String>> {
        let Deed::Finish { answer } = Deed::read(call)? else {
            return Ok(None);
        };
        if answer.is_empty() && self.queue.has_begun() && !self.is_checked {
            self.is_checked = true;
            let apps = self.doer.hand.running_apps().await.unwrap_or_default();
            if let Some(check) = is_all_done(&self.talk.request, &apps) {
                self.has_called = true;
                self.link.answer(call, &Ok("önce kontrol et".to_owned()));
                self.ask(&check).await;
                return Ok(None);
            }
        }
        self.link.answer(call, &Ok("gösterildi".to_owned()));
        let said = self.talk.take_said();
        Ok(self.answer(match clean(&answer) {
            // Nothing was done, so it was a question, and it was answered aloud.
            answer if answer.is_empty() && !self.queue.has_begun() => said,
            answer => answer,
        }))
    }

    /// The model stopped without an answer. What it says aloud is often half a
    /// sentence, or about something else, so it is asked for a proper one first.
    async fn settle_turn(&mut self) -> Option<String> {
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
        self.ask(REMINDER).await;
        None
    }

    pub(super) async fn ask(&mut self, text: &str) {
        let picture = self.sight.look(&self.doer.hand, &self.doer.screen).await;
        self.link.ask(text, &picture);
        self.asked_at = Instant::now();
    }

    /// Ends a typed request. A conversation goes on.
    fn answer(&mut self, answer: String) -> Option<String> {
        self.queue.start_over();
        self.doer.elsewhere.lock().unwrap().take();
        self.is_checked = false;
        self.reminders = 0;
        self.talk.answer(&answer);
        if self.microphone.is_none() {
            return Some(answer);
        }
        // The person may want to hear what they asked for.
        tell(&self.doer.browser, "media.unhush");
        match answer.is_empty() {
            true => self.overlay().show_asked("", Bubble::Ready),
            false => self.overlay().show(Bubble::Listening { said: answer }),
        }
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

    async fn show_screen(&mut self) {
        if self.is_close {
            return;
        }
        if !self.queue.is_busy() {
            self.sight.follow(&mut self.doer).await;
        }
        let (hand, screen) = (&self.doer.hand, &self.doer.screen);
        if let Some(picture) = self.sight.look_again(hand, screen).await {
            self.link.show(&picture);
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
