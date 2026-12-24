//! What the person and the model say to each other during a session.

use std::time::Duration;

use tokio::time::Instant;

use super::consent::Consent;
use super::notes::Notes;

/// Words come in pieces, and "evet" may go on with "yapma".
const PAUSE: Duration = Duration::from_millis(600);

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

    /// When the reply to a question can be taken as complete.
    pub fn reply_ends(&self) -> Option<Instant> {
        self.reply.as_ref().map(|(_, at)| *at + PAUSE)
    }

    /// What is neither yes nor no is forgotten, so that it can be said again.
    pub fn take_reply(&mut self) {
        if let Some((reply, _)) = self.reply.take() {
            self.consent.settle(&reply);
        }
    }

    pub fn say(&mut self, words: &str) {
        self.said.push_str(words);
    }

    /// What the model said aloud since last time.
    pub fn take_said(&mut self) -> String {
        std::mem::take(&mut self.said).trim().to_owned()
    }

    pub fn answer(&mut self, answer: &str) {
        self.notes.add(&self.request, answer);
        self.request.clear();
        self.answer = Some(answer.to_owned());
    }

    /// What the person may still be reading.
    pub fn take_answer(&mut self) -> Option<String> {
        self.answer.take()
    }
}

impl Drop for Talk {
    fn drop(&mut self) {
        // An open question is not to be answered any more.
        self.consent.give(false);
        if !self.request.trim().is_empty() {
            self.notes.add(&self.request, "yarıda kaldı");
        }
    }
}

/// Now and then marks meant for the model itself slip into an answer, and what
/// follows them makes no sense.
pub fn clean(answer: &str) -> String {
    answer
        .split("<ctrl")
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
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

    #[tokio::test]
    async fn takes_a_reply_only_as_a_whole() {
        for (words, expected) in [(["Ev", "et."], true), (["Evet", " yapma"], false)] {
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
            talk.take_reply();
            assert_eq!(!consent.is_awaited(), expected);
            drop(talk);
            assert_eq!(question.await.unwrap(), expected);
        }
    }
}
