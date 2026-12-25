//! Asks the person before something is done that is hard to undo.

use std::sync::atomic::Ordering;
use std::time::Duration;

use anyhow::{Result, bail, ensure};

use super::caution::{Surroundings, question};
use super::click::question_about_click;
use super::consent::Answer;
use super::doer::Doer;
use super::matching::fold;
use super::scope::unasked;
use crate::live::Deed;
use crate::shell::Bubble;

/// Until then the question can still be seen in pictures.
const QUESTION_LEAVES: Duration = Duration::from_millis(300);

const EXPLAIN: &str = "henüz tıklanmadı: bunu geri almak zor olabilir. Ekranda yazana bak, kime ne olacağını effect alanına yazıp yeniden çağır";
const ALREADY: &str = "yapılmadı: kişi bunu bu istekte zaten onayladı ve yapıldı. Kutu ya da form boşaldıysa gönderilmiş demektir, baştan doldurma. İstenen olduysa finish'i çağır, gerçekten bir kez daha gerekiyorsa yeniden çağır";

/// What was approved and done. A form that is empty again after it was sent looks
/// to the model as if it was never filled in.
#[derive(Debug, Default)]
pub struct Approved {
    done: Vec<String>,
    /// The model was told once, and wants it again all the same.
    is_told: bool,
}

impl Approved {
    pub fn start_over(&mut self) {
        *self = Self::default();
    }

    /// Whether the model should think again first.
    fn is_again(&mut self, deed: &str) -> bool {
        let is_again = !self.is_told && self.done.iter().any(|done| done == deed);
        self.is_told = is_again;
        is_again
    }
}

impl Doer {
    /// The button may only say "At". The person has to know what that does.
    pub(super) fn want_effect(&self, deed: &Deed) -> Result<()> {
        let Deed::Click {
            what, effect: None, ..
        } = deed
        else {
            return Ok(());
        };
        let is_clear = question_about_click(what, None, None).is_none()
            || self.is_explained.swap(true, Ordering::Relaxed);
        ensure!(is_clear, EXPLAIN);
        Ok(())
    }

    /// Fails when the person does not want it.
    pub(super) async fn ask_person(
        &self,
        deed: &Deed,
        place: &Surroundings,
        request: &str,
    ) -> Result<()> {
        let question =
            question(deed, place).or_else(|| unasked(deed, place.found.as_deref(), request));
        let Some(question) = question else {
            return Ok(());
        };
        let subject = subject_of(deed, place);
        ensure!(!self.approved.lock().unwrap().is_again(&subject), ALREADY);
        self.overlay.show(Bubble::Question(question));
        self.is_explained.store(false, Ordering::Relaxed);
        let answer = self.consent.wait().await;
        if answer != Answer::Yes {
            self.overlay.show(Bubble::Working(String::new()));
            tokio::time::sleep(QUESTION_LEAVES).await;
        }
        match answer {
            Answer::Yes => self.approved.lock().unwrap().done.push(subject),
            Answer::No => bail!("kişi buna izin vermedi, vazgeç"),
            Answer::Instead(wish) => {
                bail!("yapılmadı, kişi bunun yerine şunu istedi: “{wish}”")
            }
        }
        Ok(())
    }
}

/// The same button, or the same keys after the same text, is the same thing.
fn subject_of(deed: &Deed, place: &Surroundings) -> String {
    match deed {
        Deed::Click { what, .. } => fold(place.found.as_deref().unwrap_or(what)),
        Deed::Press { keys, .. } => {
            let typed = place.typed.as_deref().unwrap_or_default();
            format!("{} {}", keys.join("+"), fold(typed))
        }
        deed => format!("{deed:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_once_that_something_was_done_already() {
        let mut approved = Approved::default();
        assert!(!approved.is_again("gonder"));
        approved.done.push("gonder".into());
        assert!(approved.is_again("gonder"));
        assert!(!approved.is_again("gonder"), "the model insists");
        approved.start_over();
        assert!(!approved.is_again("gonder"));
    }
}
