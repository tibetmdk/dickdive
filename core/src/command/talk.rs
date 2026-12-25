//! What the person and the model say to each other during a session.

use std::time::Duration;

use tokio::time::Instant;

use super::consent::{Answer, Consent};
use super::notes::Notes;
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

    /// What was asked for before the current request.
    pub fn earlier_request(&self) -> Option<String> {
        self.notes.latest_request()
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

    /// The same, if it is a whole sentence. Often it breaks off.
    pub fn take_sentence(&mut self) -> String {
        match self.said.trim_end().ends_with(['.', '!', '?']) {
            true => self.take_said(),
            false => String::new(),
        }
    }

    pub fn answer(&mut self, answer: &str) {
        let outcome = if answer.is_empty() {
            "yapıldı"
        } else {
            answer
        };
        self.notes.add(&self.request, outcome);
        self.request.clear();
        self.answer = Some(answer.to_owned()).filter(|answer| !answer.is_empty());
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
const MARK: &str = "<ctrl";

/// What comes before such a mark is often cut off as well.
pub fn is_garbled(answer: &str) -> bool {
    answer.contains(MARK)
}

/// Leaves out what follows a mark, which makes no sense.
pub fn clean(answer: &str) -> String {
    answer
        .split(MARK)
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_only_whole_sentences_for_an_answer() {
        let mut talk = Talk::new(Notes::default(), Consent::default());
        talk.say("En yüksek fatura 612");
        assert_eq!(talk.take_sentence(), "");
        talk.say(" TL ile Elektrik faturasıdır. ");
        assert_eq!(
            talk.take_sentence(),
            "En yüksek fatura 612 TL ile Elektrik faturasıdır."
        );
        assert_eq!(talk.take_sentence(), "");
    }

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
