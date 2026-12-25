//! The person's word on a deed that is about to be done.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

use super::phrase::Phrase;

const PERSON_ANSWERS: Duration = Duration::from_secs(60);

/// A question the person has not answered yet.
#[derive(Clone, Default)]
pub struct Consent(Arc<Mutex<Option<oneshot::Sender<bool>>>>);

impl Consent {
    pub fn is_awaited(&self) -> bool {
        let waiting = self.0.lock().unwrap();
        waiting.as_ref().is_some_and(|answer| !answer.is_closed())
    }

    /// Returns whether there was a question to answer.
    pub fn give(&self, yes: bool) -> bool {
        let waiting = self.0.lock().unwrap().take();
        waiting.is_some_and(|answer| answer.send(yes).is_ok())
    }

    pub async fn wait(&self) -> bool {
        let (sender, answer) = oneshot::channel();
        *self.0.lock().unwrap() = Some(sender);
        matches!(timeout(PERSON_ANSWERS, answer).await, Ok(Ok(true)))
    }

    /// Takes a typed or spoken yes or no when that is what is waited for.
    pub fn settle(&self, words: &str) -> bool {
        self.is_awaited()
            && match meaning(words) {
                Some(yes) => self.give(yes),
                None => false,
            }
    }
}

const YES: [&str; 16] = [
    "evet",
    "olur",
    "tamam",
    "tamamdir",
    "onayla",
    "onayliyorum",
    "yap",
    "yapabilirsin",
    "gonder",
    "kaydet",
    "sil",
    "aynen",
    "tabii",
    "tabi",
    "okey",
    "yes",
];
const NO: [&str; 12] = [
    "hayir",
    "yok",
    "iptal",
    "vazgec",
    "vazgectim",
    "dur",
    "istemiyorum",
    "olmaz",
    "sakin",
    "bekle",
    "degil",
    "no",
];
/// More words than this are about something else.
const MOST_WORDS: usize = 4;

/// Whether an answer means yes or no. A no among the words outweighs a yes, and
/// anything that is not clear counts as neither.
fn meaning(answer: &str) -> Option<bool> {
    let phrase = Phrase::new(answer);
    let words = phrase.words();
    if words.is_empty() || words.len() > MOST_WORDS {
        return None;
    }
    // Turkish says no with an ending: "gönderme", "yapma", "silmesin".
    let refuses = |word: &&str| {
        NO.contains(word)
            || ["me", "ma", "mesin", "masin", "meyin", "mayin"]
                .iter()
                .any(|ending| word.strip_suffix(ending).is_some_and(|stem| stem.len() > 1))
    };
    if words.iter().any(refuses) {
        return Some(false);
    }
    let is_open = words
        .iter()
        .any(|word| ["ama", "once", "mi", "mu"].contains(word));
    (!is_open && words.iter().any(|word| YES.contains(word))).then_some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn understands_yes_and_no_as_people_say_them() {
        for yes in [
            "Evet.",
            "evet gönder",
            "Tamam, yap.",
            "Olur kanka",
            "Evet, evet.",
        ] {
            assert_eq!(meaning(yes), Some(true), "{yes}");
        }
        for no in [
            "hayır",
            "Yok, gönderme.",
            "Evet yapma",
            "Dur",
            "Hayır, istemiyorum",
            "silme",
        ] {
            assert_eq!(meaning(no), Some(false), "{no}");
        }
        for neither in [
            "",
            "ne diyorsun",
            "tamam ama önce adını değiştir",
            "gönderilsin mi",
            "Eğer bir cevap ya",
        ] {
            assert_eq!(meaning(neither), None, "{neither}");
        }
    }
}
