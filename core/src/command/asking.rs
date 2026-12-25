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
use crate::live::{Deed, Point};
use crate::shell::Bubble;

/// Until then the question can still be seen in pictures.
const QUESTION_LEAVES: Duration = Duration::from_millis(300);

const EXPLAIN: &str = "henüz tıklanmadı: bunu geri almak zor olabilir. Ekranda yazana bak, kime ne olacağını effect alanına yazıp yeniden çağır";
const ALREADY: &str = "yapılmadı: kişi bunu bu istekte zaten onayladı ve yapıldı. Kutu ya da form boşaldıysa gönderilmiş demektir, baştan doldurma. İstenen olduysa finish'i çağır, gerçekten bir kez daha gerekiyorsa yeniden çağır";

/// Clicks this close to each other are on the same button.
const SAME_PLACE: f64 = 40.0;

/// What was approved and done. A form that is empty again after it was sent looks
/// to the model as if it was never filled in.
#[derive(Debug, Default)]
pub struct Approved {
    done: Vec<Subject>,
    /// The model was told once, and wants it again all the same.
    is_told: bool,
}

/// What the person is asked about.
#[derive(Debug, Clone)]
struct Subject {
    /// Many things on a page may have the same one, like the hearts in a list.
    name: String,
    /// What the model calls it.
    what: String,
    spot: Option<Point>,
}

impl Approved {
    pub fn start_over(&mut self) {
        *self = Self::default();
    }

    /// Whether the model should think again first.
    fn is_again(&mut self, subject: &Subject) -> bool {
        let is_again = !self.is_told && self.done.iter().any(|done| done.is_same(subject));
        self.is_told = is_again;
        is_again
    }
}

impl Subject {
    fn of(deed: &Deed, place: &Surroundings) -> Self {
        let (name, what) = match deed {
            Deed::Click { what, .. } => {
                let found = place.found.as_deref().unwrap_or(what);
                (fold(found), fold(what))
            }
            Deed::Press { keys, .. } => {
                let typed = place.typed.as_deref().unwrap_or_default();
                (keys.join("+"), fold(typed))
            }
            deed => (format!("{deed:?}"), String::new()),
        };
        let spot = place.spot;
        Self { name, what, spot }
    }

    fn is_same(&self, other: &Self) -> bool {
        let is_close = |a: Point, b: Point| (a.0 - b.0).hypot(a.1 - b.1) <= SAME_PLACE;
        let is_there = self
            .spot
            .zip(other.spot)
            .is_some_and(|(a, b)| is_close(a, b));
        self.name == other.name && (self.what == other.what || is_there)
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
        let subject = Subject::of(deed, place);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Button;

    fn click(what: &str, found: &str, spot: Point) -> Subject {
        let deed = Deed::Click {
            at: (0.0, 0.0),
            what: what.into(),
            button: Button::Left,
            times: 1,
            small: false,
            effect: None,
        };
        let place = Surroundings {
            found: Some(found.into()),
            spot: Some(spot),
            ..Surroundings::default()
        };
        Subject::of(&deed, &place)
    }

    #[test]
    fn tells_once_that_something_was_done_already() {
        let mut approved = Approved::default();
        let send = click("Gönder", "Gönder", (50.0, 490.0));
        assert!(!approved.is_again(&send));
        approved.done.push(send.clone());
        // The page has scrolled, or it is called something else now.
        let scrolled = click("Gönder", "Gönder", (50.0, 640.0));
        let renamed = click("Formu yolla", "Gönder", (54.0, 492.0));
        assert!(approved.is_again(&scrolled));
        assert!(!approved.is_again(&scrolled), "the model insists");
        assert!(approved.is_again(&renamed));
        approved.start_over();
        assert!(!approved.is_again(&send));
    }

    #[test]
    fn tells_things_of_the_same_name_apart() {
        let mut approved = Approved::default();
        approved
            .done
            .push(click("Beyaz lambanın kalbi", "♡", (279.0, 560.0)));
        assert!(!approved.is_again(&click("Sarı şemsiyenin kalbi", "♡", (588.0, 560.0))));
    }
}
