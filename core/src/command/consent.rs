//! The person's word on a deed that is about to be done.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

use super::phrase::Phrase;

const PERSON_ANSWERS: Duration = Duration::from_secs(60);

/// What the person says to a question.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Yes,
    No,
    /// Not this, but what they said.
    Instead(String),
}

/// A question the person has not answered yet.
#[derive(Clone, Default)]
pub struct Consent(Arc<Mutex<Option<oneshot::Sender<Answer>>>>);

impl Consent {
    pub fn is_awaited(&self) -> bool {
        let waiting = self.0.lock().unwrap();
        waiting.as_ref().is_some_and(|answer| !answer.is_closed())
    }

    /// Returns whether there was a question to answer.
    pub fn give(&self, reply: Answer) -> bool {
        let waiting = self.0.lock().unwrap().take();
        waiting.is_some_and(|answer| answer.send(reply).is_ok())
    }

    pub async fn wait(&self) -> Answer {
        let (sender, answer) = oneshot::channel();
        *self.0.lock().unwrap() = Some(sender);
        let Ok(Ok(answer)) = timeout(PERSON_ANSWERS, answer).await else {
            tracing::info!("nobody answered, which means no");
            return Answer::No;
        };
        tracing::info!(?answer, "the question is settled");
        answer
    }

    /// Takes a typed or spoken yes or no when that is what is waited for.
    /// Returns what it was taken for.
    pub fn settle(&self, words: &str) -> Option<Answer> {
        let answer = meaning(words).filter(|_| self.is_awaited())?;
        tracing::debug!(words, "taken for an answer");
        self.give(answer.clone()).then_some(answer)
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
/// More words than this are more than a yes.
const MOST_WORDS: usize = 4;

/// What an answer means. A no among the words outweighs a yes, and anything that
/// is not clear counts as nothing.
fn meaning(answer: &str) -> Option<Answer> {
    let phrase = Phrase::new(answer);
    let words = phrase.words();
    // "Tamam ama önce şunu yap" is no yes either.
    let has_condition = words.iter().any(|word| ["ama", "once"].contains(word));
    let refuses_first = words.first().is_some_and(refuses);
    if refuses_first || has_condition || words.len() <= MOST_WORDS && words.iter().any(refuses) {
        let is_more = |word: &&&str| !refuses(word) && !YES.contains(word);
        return Some(match words.iter().filter(is_more).count() {
            0 => Answer::No,
            _ => Answer::Instead(answer.trim().to_owned()),
        });
    }
    let is_question = words.iter().any(|word| ["mi", "mu"].contains(word));
    let is_yes = words.len() <= MOST_WORDS && words.iter().any(|word| YES.contains(word));
    (is_yes && !is_question).then_some(Answer::Yes)
}

/// Turkish says no with an ending as well: "gönderme", "yapma", "silmesin".
fn refuses(word: &&str) -> bool {
    NO.contains(word)
        || ["me", "ma", "mesin", "masin", "meyin", "mayin"]
            .iter()
            .any(|ending| word.strip_suffix(ending).is_some_and(|stem| stem.len() > 1))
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
            assert_eq!(meaning(yes), Some(Answer::Yes), "{yes}");
        }
        for no in [
            "hayır",
            "Yok, gönderme.",
            "Evet yapma",
            "Dur",
            "Hayır, istemiyorum",
            "silme",
            "Hayır hayır hayır hayır hayır.",
        ] {
            assert_eq!(meaning(no), Some(Answer::No), "{no}");
        }
        for neither in ["", "ne diyorsun", "gönderilsin mi", "Eğer bir cevap ya"] {
            assert_eq!(meaning(neither), None, "{neither}");
        }
    }

    #[test]
    fn hears_what_is_wanted_instead() {
        for instead in [
            "Hayır, önce /play yaz sadece.",
            "Hayır hayır hayır hayır hayır hayır. Konuşmadan at sadece.",
            "Hayır, adını değiştir",
            "tamam ama önce adını değiştir",
        ] {
            assert_eq!(
                meaning(instead),
                Some(Answer::Instead(instead.into())),
                "{instead}"
            );
        }
    }
}
