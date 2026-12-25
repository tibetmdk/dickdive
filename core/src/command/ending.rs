//! Decides when a request is over, and with which answer.

use anyhow::Result;

use super::doer::Done;
use super::progress::is_all_done;
use super::questions::{is_answer, wants_words};
use super::queue::Outcome;
use super::talk::{clean, is_garbled};
use super::waiting::tell;
use super::watch::Watch;
use crate::live::{Call, Deed};
use crate::shell::Bubble;

/// Sent when the model ends its turn without finishing the request.
const REMINDER: &str = "İstek tamamlandıysa finish'i çağır. Tamamlanmadıysa görüntüye bakıp sıradaki adımı at. Yapılamıyorsa nedenini finish'in answer alanına yaz.";
/// Asked once when a question ends without an answer.
const UNANSWERED: &str = "Kişi bir şey sordu ama cevap vermedin. Cevabı finish'in answer alanına yaz, başka bir şeye dokunma.";
const MAX_REMINDERS: u32 = 3;

/// Asked once when the model ends without a word after a step that did nothing.
/// The person would take that for done.
const IN_VAIN: &str = "Son adımın ekranda bir şey değiştirmedi. İstenen gerçekten oldu mu? Olduysa finish'i yeniden çağır. Olmadıysa başka bir yol dene, sayfada olması gerekeni find_on_page ile ara. Yapılamıyorsa nedenini finish'in answer alanına yaz.";

impl Watch {
    /// Whether nothing is left to do, so that the model does not have to look once
    /// more. That takes a second or two, and it likes to change what is done.
    pub(super) fn is_over(&self, outcome: &Outcome) -> bool {
        let has_worked = matches!(outcome, Ok(Done::Worked(_)));
        let request = &self.talk.request;
        has_worked && self.queue.has_done_all(request) && is_all_done(request, &[]).is_none()
    }

    /// The model says that it is done. Returns the answer when that is so and
    /// the request was a typed one.
    pub(super) async fn finish(&mut self, call: &Call) -> Result<Option<String>> {
        let Deed::Finish { mut answer } = Deed::read(call)? else {
            return Ok(None);
        };
        let wants_words = wants_words(&self.talk.request);
        if answer.is_empty() && wants_words {
            answer = Some(self.talk.take_said())
                .filter(|it| is_answer(it))
                .unwrap_or_default();
        }
        if answer.is_empty() && (wants_words || self.queue.has_begun()) && !self.is_checked {
            self.is_checked = true;
            let apps = self.doer.hand.running_apps().await.unwrap_or_default();
            let request = self.talk.request.trim();
            let check = match self.queue.is_in_vain {
                true => Some(IN_VAIN.to_owned()),
                false if wants_words => Some(UNANSWERED.to_owned()),
                false => self.queue.left_out(request).map(|it| left_out(&it)),
            };
            let check = check
                .map(|check| format!("İstek: {request}\n{check}"))
                .or_else(|| is_all_done(request, &apps));
            if let Some(check) = check {
                self.has_called = true;
                self.link.answer(call, &Ok("önce kontrol et".to_owned()));
                self.ask(&check).await;
                return Ok(None);
            }
        }
        if is_garbled(&answer) && !self.is_garbled {
            self.is_garbled = true;
            let reason = "cevap yarım geldi, yalnızca kısa cevabı yeniden yaz".to_owned();
            self.has_called = true;
            self.link.answer(call, &Err(reason));
            self.remind().await;
            return Ok(None);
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
    pub(super) async fn settle_turn(&mut self) -> Option<String> {
        let said = self.talk.take_said();
        // Asked to go on, it would look for something to do.
        let is_enough = wants_words(&self.talk.request) || self.reminders > 0;
        if is_enough && is_answer(&said) {
            return self.answer(said);
        }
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
        self.remind().await;
        None
    }

    /// Without being told what it was about, the model asks for that.
    async fn remind(&mut self) {
        let so_far = self.queue.steps.so_far(&self.talk.request);
        self.ask(&format!("{so_far}\n{REMINDER}")).await;
    }

    /// Ends a typed request. A conversation goes on.
    pub(super) fn answer(&mut self, answer: String) -> Option<String> {
        self.queue.start_over();
        self.doer.approved.lock().unwrap().start_over();
        self.doer.elsewhere.lock().unwrap().take();
        self.is_checked = false;
        self.is_garbled = false;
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
}

fn left_out(thing: &str) -> String {
    format!(
        "Kişi son olarak şunu da istedi: “{thing}”. Adımlarında bu görünmüyor. Olmadıysa şimdi yap, gerekirse find_on_page ile ara. Olduysa finish'i yeniden çağır. Yapılamıyorsa nedenini answer alanına yaz."
    )
}
