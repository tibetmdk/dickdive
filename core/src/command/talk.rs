//! What the person and the model say to each other during a session.

use std::time::Duration;

use tokio::time::Instant;

use super::consent::{Answer, Consent};
use super::notes::Notes;
use super::repetition::wants_repetition;
use crate::senses::Microphone;

/// Words come in pieces, and "evet" may go on with "yapma".
const PAUSE: Duration = Duration::from_millis(500);

/// How the person takes part.
pub enum Wish<'a> {
    Typed(&'a str),
    Spoken(Microphone),
}

pub struct Talk {
    notes: Notes,
    consent: Consent,
    /// What the person asked for since the last answer.
    pub request: String,
    /// Whether that wants the same done several times, once the judge has said so.
    pub repeats: Option<bool>,
    /// What they say to a question of the assistant, and when they last did.
    reply: Option<(String, Instant)>,
    said: String,
    /// The last answer, until the person goes on.
    answer: Option<String>,
}

impl Talk {
    pub fn new(notes: Notes, consent: Consent) -> Self {
        Self {
            notes,
            consent,
            request: String::new(),
            repeats: None,
            reply: None,
            said: String::new(),
            answer: None,
        }
    }

    pub fn hear(&mut self, words: &str) {
        if self.consent.is_awaited() {
            let (reply, at) = self
                .reply
                .get_or_insert_with(|| (String::new(), Instant::now()));
            reply.push_str(words);
            *at = Instant::now();
            return;
        }
        self.answer = None;
        self.request.push_str(words);
    }

    /// Takes out what was said last, because it was said to somebody else.
    pub fn take_back(&mut self, sentence: &str) {
        if let Some(rest) = self.request.strip_suffix(sentence) {
            self.request.truncate(rest.len());
        }
    }

    /// Nothing has come of it, and nobody waits for that any more.
    pub fn forget(&mut self) {
        self.request.clear();
        self.repeats = None;
    }

    pub fn wants_repetition(&self) -> bool {
        wants_repetition(&self.request, self.repeats)
    }

    /// What was asked for before the current request.
    pub fn earlier_request(&self) -> Option<String> {
        self.notes.latest_request()
    }

    /// The latest few of them, for a model that was not there.
    pub fn earlier_requests(&self) -> Option<String> {
        self.notes.recent()
    }

    /// When the reply to a question can be taken as complete.
    pub fn reply_ends(&self) -> Option<Instant> {
        self.reply.as_ref().map(|(_, at)| *at + PAUSE)
    }

    /// What is neither yes nor no is forgotten, so that it can be said again.
    /// Returns whether it was one of them.
    pub fn take_reply(&mut self) -> bool {
        let reply = self.reply.take();
        let answer = reply.and_then(|(reply, _)| self.consent.settle(&reply));
        if let Some(Answer::Instead(wish)) = &answer {
            self.request.push(' ');
            self.request.push_str(wish);
        }
        answer.is_some()
    }

    pub fn say(&mut self, words: &str) {
        self.said.push_str(words);
    }

    /// What the model said aloud since last time.
    pub fn take_said(&mut self) -> String {
        std::mem::take(&mut self.said).trim().to_owned()
    }

    pub fn answer(&mut self, answer: &str) {
        let outcome = if answer.is_empty() {
            "yapıldı"
        } else {
            answer
        };
        self.notes.add(&self.request, outcome);
        self.forget();
        self.answer = Some(answer.to_owned()).filter(|answer| !answer.is_empty());
    }

    pub fn last_answer(&self) -> String {
        self.answer.clone().unwrap_or_default()
    }

    /// What the person may still be reading.
    pub fn take_answer(&mut self) -> Option<String> {
        self.answer.take()
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        // An open question is not to be answered any more.
        self.consent.give(Answer::No);
        if !self.request.trim().is_empty() {
            self.notes.add(&self.request, "yarıda kaldı");
        }
    }
}

/// Now and then marks meant for the model itself slip into an answer.
const MARKS: [&str; 2] = ["<ctrl", "<call"];

/// What comes before such a mark is often cut off as well.
pub fn is_garbled(answer: &str) -> bool {
    let is_cut = !clean(answer).ends_with(['.', '!', '?']);
    MARKS.iter().any(|mark| answer.contains(mark)) && is_cut
}

/// Leaves out what follows a mark, which makes no sense.
pub fn clean(answer: &str) -> String {
    let marks = MARKS.iter().filter_map(|mark| answer.find(mark));
    let end = marks.min().unwrap_or(answer.len());
    answer[..end].trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_what_was_answered_and_what_was_left() {
        let notes = Notes::default();
        let mut talk = Talk::new(notes.clone(), Consent::default());
        talk.hear("müziği ");
        talk.hear("aç");
        talk.answer("Açtım.");
        talk.hear("sesi kıs");
        drop(talk);
        let recent = notes.recent().unwrap();
        assert!(recent.contains("müziği aç | Sonuç: Açtım."));
        assert!(recent.contains("sesi kıs | Sonuç: yarıda kaldı"));
    }

    #[test]
    fn forgets_what_was_said_to_somebody_else() {
        let mut talk = Talk::new(Notes::default(), Consent::default());
        talk.hear("Müziği aç.");
        talk.hear(" Kanka geliyorum.");
        talk.take_back(" Kanka geliyorum.");
        assert_eq!(talk.request, "Müziği aç.");
        talk.take_back("Başka söz");
        assert_eq!(talk.request, "Müziği aç.");
    }

    #[tokio::test]
    async fn takes_a_reply_only_as_a_whole() {
        for (words, expected) in [
            (["Ev", "et."], Answer::Yes),
            (["Evet", " yapma"], Answer::No),
        ] {
            let consent = Consent::default();
            let mut talk = Talk::new(Notes::default(), consent.clone());
            talk.hear("mesajı gönder");
            let question = tokio::spawn({
                let consent = consent.clone();
                async move { consent.wait().await }
            });
            tokio::task::yield_now().await;
            for word in words {
                talk.hear(word);
            }
            assert!(talk.take_reply() && !consent.is_awaited());
            drop(talk);
            assert_eq!(question.await.unwrap(), expected);
        }
    }
}
