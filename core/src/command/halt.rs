//! Stops the work when the person says so. The model hears it as well, but it
//! likes to finish first what it is up to.

use std::time::Duration;

use tokio::time::Instant;

use super::phrase::Phrase;
use super::watch::Watch;

/// Each of these is enough, as long as nothing else is said.
const STOPS: [&str; 10] = [
    "dur",
    "durun",
    "durdur",
    "birak",
    "yeter",
    "vazgec",
    "iptal",
    "kes",
    "stop",
    "durabilirsin",
];
/// May be said along with it.
const ALONG: [&str; 14] = [
    "tamam",
    "hayir",
    "yapma",
    "yok",
    "isi",
    "islemi",
    "yaptigin",
    "yaptigini",
    "her",
    "seyi",
    "artik",
    "bir",
    "dakika",
    "lan",
];
/// "Dur" may still become "durdur videoyu", unless a full stop came with it.
const GOES_ON: Duration = Duration::from_millis(350);
/// What is said after this long is a sentence of its own.
const PAUSE: Duration = Duration::from_millis(1200);

pub const HALTED: &str =
    "kişi durdurdu. Bunu yapma, başka bir şey de yapma, yeni bir istek gelene kadar bekle";

/// Listens for a stop among the words of the person.
#[derive(Default)]
pub struct Halt {
    sentence: String,
    heard_at: Option<Instant>,
    /// When it is sure that nothing else was meant.
    due: Option<Instant>,
    /// Stopped, and nothing new was asked for since.
    pub is_on: bool,
}

impl Halt {
    /// `is_working` tells whether there is anything to stop.
    pub fn hear(&mut self, words: &str, is_working: bool) {
        let now = Instant::now();
        // The rest of a word is small, and another word has a space before it.
        let begins = words.starts_with(char::is_uppercase);
        let has_paused = self.heard_at.is_none_or(|at| at + PAUSE < now);
        let is_new = begins || has_paused || has_ended(&self.sentence);
        if is_new {
            self.sentence.clear();
        }
        self.sentence.push_str(words);
        self.heard_at = Some(now);
        let is_stop = means_stop(&self.sentence);
        // Said once more, it is no new request either.
        self.is_on &= is_stop;
        self.due = (is_stop && is_working).then(|| match has_ended(words) {
            true => now,
            false => now + GOES_ON,
        });
    }

    pub fn due(&self) -> Option<Instant> {
        self.due
    }

    fn take_effect(&mut self) {
        self.due = None;
        self.is_on = true;
    }
}

impl Watch {
    /// Lets go of everything, and does nothing more until something is asked for.
    pub(super) async fn halt(&mut self) {
        tracing::info!("stopped by voice");
        self.halt.take_effect();
        let stopped = self.queue.halt();
        self.doer.hand.rest().await;
        self.doer.waiting.lock().unwrap().take();
        for call in stopped {
            self.link.answer(&call, &Err(HALTED.to_owned()));
        }
        self.is_close = false;
        self.has_called = false;
        self.talk.take_said();
        self.answer("Durdum.".to_owned());
    }

    /// Whether there is a request that is not over yet.
    pub(super) fn is_working(&self) -> bool {
        self.queue.is_busy() || self.queue.has_begun() || !self.talk.request.trim().is_empty()
    }
}

pub(super) fn has_ended(words: &str) -> bool {
    words.trim_end().ends_with(['.', '!', '?'])
}

fn means_stop(sentence: &str) -> bool {
    let phrase = Phrase::new(sentence);
    let words = phrase.words();
    words.iter().any(|word| STOPS.contains(word))
        && words
            .iter()
            .all(|word| STOPS.contains(word) || ALONG.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_stop_from_a_request() {
        for sentence in [
            "Dur.",
            "Dur dur dur!",
            "Tamam, bırak artık",
            "Yaptığın işi bırak.",
            "Hayır, vazgeç.",
        ] {
            assert!(means_stop(sentence), "{sentence}");
        }
        for sentence in [
            "Videoyu durdur.",
            "Durma, devam et",
            "Tamam.",
            "Dur, onu değil sağdakini aç",
            "Sesi kes",
        ] {
            assert!(!means_stop(sentence), "{sentence}");
        }
    }

    #[test]
    fn waits_for_the_rest_of_a_word() {
        let mut halt = Halt::default();
        halt.hear("Brave'i aç", false);
        halt.hear("Dur", true);
        assert!(halt.due().is_some_and(|due| due > Instant::now()));
        halt.hear("dur videoyu.", true);
        assert!(halt.due().is_none());
        halt.hear("Dur.", true);
        assert!(halt.due().is_some_and(|due| due <= Instant::now()));
    }

    #[test]
    fn a_stop_with_nothing_to_stop_is_for_the_model() {
        let mut halt = Halt::default();
        halt.hear("Durdur.", false);
        assert!(halt.due().is_none());
    }

    #[test]
    fn goes_on_with_the_next_request() {
        let mut halt = Halt::default();
        halt.hear("Dur.", true);
        halt.take_effect();
        halt.hear("Dur!", false);
        assert!(halt.is_on);
        halt.hear("Brave'i aç.", false);
        assert!(!halt.is_on);
    }
}
