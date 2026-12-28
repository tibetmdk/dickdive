//! Works on a request together with the model that watches the screen: it sees
//! the picture, moves, and sees what came of it, over one open connection.

use std::time::Duration;

use anyhow::{Result, anyhow};
use tokio::time::{Instant, MissedTickBehavior, interval};

use super::course::Course;
use super::doer::{Doer, Done};
use super::ear::{ASIDE, Ear};
use super::halt::{HALTED, Halt};
use super::looking::Looking;
use super::notes::Notes;
use super::queue::{Outcome, Queue, told};
use super::sight::Sight;
use super::talk::{Talk, Wish};
use super::waiting::{listen, until};
use super::windows::in_picture;
use crate::live::{Call, Event, Link};
use crate::senses::{Microphone, Screen};
use crate::shell::{Bubble, Busy, Overlay};

/// The model takes no more pictures than this.
const BETWEEN_PICTURES: Duration = Duration::from_secs(1);
/// A model that says nothing for this long will not say anything any more.
const SILENCE: Duration = Duration::from_secs(20);
/// A conversation dozes off when nothing was said or done for this long.
const LULL: Duration = Duration::from_secs(15);

pub struct Watch {
    pub(super) link: Link,
    /// When it had to be made again.
    pub(super) relinked_at: Option<Instant>,
    pub(super) sight: Sight,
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
    pub(super) is_checked: bool,
    /// It was asked again for an answer that came in pieces.
    pub(super) is_garbled: bool,
    pub(super) talk: Talk,
    pub(super) halt: Halt,
    pub(super) ear: Ear,
    pub(super) course: Course,
    pub(super) looking: Looking,
    /// The list of windows that the model was told last.
    pub(super) windows: String,
    pub(super) reminders: u32,
    /// It hears, but does not look.
    pub(super) is_dozing: bool,
    /// Something was said since the connection was made.
    pub(super) has_heard: bool,
    /// Loud bits of sound in a row.
    pub(super) loud: u32,
    /// Held while something is done during a conversation, so that Escape belongs
    /// to the applications the rest of the time.
    busy: Option<Busy>,
    pub(super) active_at: Instant,
    /// Since when the model has had everything it needs for its next step.
    asked_at: Instant,
}

impl Watch {
    pub fn new(link: Link, screen: Screen, doer: Doer, notes: Notes) -> Self {
        Self {
            talk: Talk::new(notes, doer.consent.clone()),
            ear: Ear::new(doer.judge.clone()),
            course: Course::new(doer.judge.clone()),
            link,
            relinked_at: None,
            sight: Sight::new(screen),
            doer,
            microphone: None,
            queue: Queue::default(),
            looking: Looking::default(),
            windows: String::new(),
            is_close: false,
            is_answered: false,
            has_called: false,
            is_checked: false,
            is_garbled: false,
            halt: Halt::default(),
            reminders: 0,
            is_dozing: false,
            has_heard: false,
            loud: 0,
            busy: None,
            active_at: Instant::now(),
            asked_at: Instant::now(),
        }
    }

    /// Returns the answer to a typed request, or the one that ended a conversation.
    pub async fn run(&mut self, wish: Wish<'_>) -> Result<Option<String>> {
        match wish {
            Wish::Typed(request) => {
                self.talk.hear(request);
                self.ear.ask(request, None, String::new());
                if !self.look_where_meant().await {
                    self.ask(request).await;
                }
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
            self.mark_work();
            self.queue
                .start_next(&self.doer, &self.sight, &self.talk, self.asked_at)
                .await;
            let patience = self.patience();
            tokio::select! {
                event = self.link.next() => match event {
                    Ok(event) => if let Some(answer) = self.take_in(event).await? {
                        return Ok(Some(answer));
                    },
                    Err(reason) => self.relink(reason).await?,
                },
                (call, mut outcome) = self.queue.finished() => {
                    if let Some(note) = self.sight.follow(&mut self.doer).await {
                        outcome = outcome.map(|done| done.but(&note));
                    }
                    if let Some(answer) = self.report(&call, &outcome).await {
                        return Ok(Some(answer));
                    }
                }
                () = until(self.halt.due()) => self.halt().await,
                meant = self.ear.judged() => {
                    self.heed(meant).await;
                }
                () = self.course.judged() => {}
                _ = pictures.tick() => {
                    self.keep_windows_told().await;
                    self.show_screen().await;
                }
                sound = listen(&mut self.microphone) => self.hear(&sound?).await,
                () = until(self.talk.reply_ends()) => self.is_answered |= self.talk.take_reply(),
                () = until(patience), if !self.queue.is_running() => {
                    if self.microphone.is_none() {
                        return Err(anyhow!("yapay zekâ sustu, bir daha dener misin?"));
                    }
                    if !self.doze().await {
                        return Ok(self.talk.take_answer());
                    }
                }
            }
        }
    }

    /// Tells the model how it went, and shows what it looks like now. Returns the
    /// answer when a typed request ends with this.
    async fn report(&mut self, call: &Call, outcome: &Outcome) -> Option<String> {
        self.active_at = Instant::now();
        self.is_answered = false;
        if let Err(reason) = outcome {
            tracing::warn!("deed failed: {reason}");
        }
        // A model that was connected since does not know about the call.
        let is_known = !self.queue.take_disowned();
        if is_known {
            self.link.answer(call, &told(outcome));
        }
        if !matches!(outcome, Ok(Done::Said(_) | Done::Worked(_))) {
            // They were planned for a step that did not happen.
            let skipped = Err("önceki adım olmadığı için yapılmadı".to_owned());
            for call in self.queue.clear() {
                self.link.answer(&call, &skipped);
            }
        }
        self.queue.take_in(call, outcome);
        if let Ok(Done::Closeup { ask, jpeg, .. }) = outcome {
            self.link.ask(ask, None, jpeg);
            self.is_close = true;
            self.asked_at = Instant::now();
            return None;
        }
        if is_known && self.is_over(outcome) {
            return self.answer(String::new());
        }
        let steps = self.queue.steps.all();
        self.course.consider(&self.talk.request, steps);
        if !self.queue.is_busy() {
            self.ask(&self.queue.steps.next(&self.talk.request)).await;
        }
        None
    }

    /// Returns the answer when a typed request ends with this event.
    async fn take_in(&mut self, event: Event) -> Result<Option<String>> {
        if matches!(event, Event::Heard(_) | Event::Call(_)) {
            self.wake().await;
        }
        let quiet_since = std::mem::replace(&mut self.active_at, Instant::now());
        self.is_close = false;
        let is_ours = matches!(event, Event::Call(_) | Event::Said(_) | Event::TurnOver);
        let mut is_aside = self.ear.is_aside;
        if is_ours {
            self.ear.end_sentence();
        }
        if is_ours && self.microphone.is_some() && self.ear.is_undecided() {
            let meant = self.ear.judged().await;
            is_aside = self.heed(meant).await;
        }
        // The model takes the person's yes or no for a new request.
        let is_for_us = self.is_answered || self.doer.consent.is_awaited();
        let is_ignored = is_for_us || is_aside || self.halt.is_on;
        if !is_ignored && self.looks_first(&event).await {
            return Ok(None);
        }
        match event {
            Event::Call(call) if is_for_us => {
                let reason = "kişi programın sorusunu cevaplıyordu, bunu yapma".to_owned();
                self.link.answer(&call, &Err(reason));
            }
            Event::Said(_) | Event::TurnOver if is_for_us => {}
            Event::Call(call) if self.halt.is_on => {
                self.link.answer(&call, &Err(HALTED.to_owned()));
            }
            Event::Said(_) | Event::TurnOver if self.halt.is_on => {}
            Event::Call(call) if is_aside => {
                self.link.answer(&call, &Err(ASIDE.to_owned()));
            }
            Event::Said(_) | Event::TurnOver if is_aside => {}
            // The end of a turn may come after its call was already carried out.
            Event::TurnOver if std::mem::take(&mut self.has_called) => {}
            Event::Call(call) if call.name == "finish" => return self.finish(&call).await,
            Event::Call(call) => {
                self.has_called = true;
                // Aiming belongs to a step that was already taken.
                let objection = match call.name == "aim" || self.queue.is_busy() {
                    true => None,
                    false => self.course.object(),
                };
                let Some(objection) = objection else {
                    self.queue.add(call);
                    return Ok(None);
                };
                tracing::info!(objection, "stuck");
                self.link.answer(&call, &Err(objection.to_owned()));
                self.ask(&self.queue.steps.next(&self.talk.request)).await;
            }
            Event::Cancelled(ids) => self.queue.cancel(&ids),
            Event::Heard(words) => {
                self.has_heard = true;
                if !self.ear.judge.is_there() {
                    self.doer.hush.set(true);
                }
                if !is_for_us {
                    self.halt.hear(&words, self.is_working());
                    if self.halt.is_on {
                        return Ok(None);
                    }
                }
                let said = self.talk.last_answer();
                self.talk.hear(&words);
                if !is_for_us {
                    let earlier = self.talk.earlier_request();
                    self.ear.hear(&words, quiet_since);
                    self.ear.ask(&self.talk.request, earlier, said);
                }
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
            Event::Interrupted | Event::Ready => {}
        }
        Ok(None)
    }

    pub(super) async fn ask(&mut self, text: &str) {
        let picture = self.sight.look(&self.doer.hand, &self.doer.screen).await;
        let note = in_picture(&self.doer.hand, &self.doer.screen).await;
        self.link.ask(text, note.as_deref(), &picture);
        self.asked_at = Instant::now();
    }

    fn show_listening(&self) {
        let said = String::new();
        self.overlay()
            .show_asked(&self.talk.request, Bubble::Listening { said });
    }

    pub(super) async fn show_screen(&mut self) {
        if self.is_close || self.is_dozing {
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

    /// Until when to wait for something to happen.
    fn patience(&self) -> Option<Instant> {
        if self.is_dozing {
            return None;
        }
        let limit = match self.microphone {
            Some(_) => LULL,
            None => SILENCE,
        };
        Some(self.active_at + limit)
    }

    /// Something happens, so it is no time to doze off.
    pub(super) fn stir(&mut self) {
        self.active_at = Instant::now();
    }

    fn mark_work(&mut self) {
        let is_working = self.queue.is_busy() || self.queue.has_begun();
        if self.microphone.is_some() && is_working != self.busy.is_some() {
            self.busy = is_working.then(|| self.doer.overlay.busy());
        }
    }

    pub(super) fn overlay(&self) -> &Overlay {
        &self.doer.overlay
    }
}
