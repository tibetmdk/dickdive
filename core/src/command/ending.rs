//! Decides when a request is over, and with which answer.

use anyhow::Result;

use super::doer::Done;
use super::matching::fold;
use super::progress::is_all_done;
use super::queue::Outcome;
use super::talk::{clean, is_garbled};
use super::waiting::tell;
use super::watch::Watch;
use crate::live::{Call, Deed};
use crate::shell::Bubble;

/// Sent when the model ends its turn without finishing the request.
const REMINDER: &str =
    "İstek tamamlandıysa finish'i çağır. Tamamlanmadıysa görüntüye bakıp sıradaki adımı at.";
const MAX_REMINDERS: u32 = 3;

/// Words of requests that want to be told something.
const ASKING: [&str; 24] = [
    "kac", "kacta", "ne", "neler", "nerede", "nereye", "nasil", "neden", "niye", "hangi",
    "hangisi", "kim", "kimin", "mi", "mu", "soyle", "oku", "anlat", "acikla", "ozetle", "hesapla",
    "goster", "bak", "kontrol",
];

impl Watch {
    /// Whether nothing is left to do, so that the model does not have to look once
    /// more. That takes a second or two, and it likes to change what is done.
    pub(super) fn is_over(&self, outcome: &Outcome) -> bool {
        let request = &self.talk.request;
        matches!(outcome, Ok(Done::Worked(_)))
            && self.queue.was_last_of(request)
            && !asks_something(request)
            && is_all_done(request, &[]).is_none()
    }

    /// The model says that it is done. Returns the answer when that is so and
    /// the request was a typed one.
    pub(super) async fn finish(&mut self, call: &Call) -> Result<Option<String>> {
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
        if is_garbled(&answer) && !self.is_garbled {
            self.is_garbled = true;
            let reason = "cevap yarım geldi, yalnızca kısa cevabı yeniden yaz".to_owned();
            self.has_called = true;
            self.link.answer(call, &Err(reason));
            self.ask(REMINDER).await;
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

/// Nothing at all may mean that the words have not come yet.
fn asks_something(request: &str) -> bool {
    let request = fold(request);
    let mut words = request.split(|letter: char| !letter.is_alphanumeric());
    request.trim().is_empty() || request.contains('?') || words.any(|word| ASKING.contains(&word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_questions_from_orders() {
        for request in [
            "47 çarpı 6 kaç söyle",
            "ışık açık mı",
            "Saat kaçta?",
            "topla ve hesapla",
            "",
        ] {
            assert!(asks_something(request), "{request}");
        }
        for request in [
            "Sesi 30 yap",
            "hesap makinesini aç",
            "Siyah kupayı beğen",
            "sekmeyi kapat",
        ] {
            assert!(!asks_something(request), "{request}");
        }
    }
}
