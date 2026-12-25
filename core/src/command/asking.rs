//! Asks the person before something is done that is hard to undo.

use std::sync::atomic::Ordering;
use std::time::Duration;

use anyhow::{Result, bail, ensure};
use tokio::time::timeout;

use super::caution::{Surroundings, question};
use super::click::question_about_click;
use super::consent::Answer;
use super::doer::{Doer, Done, PAGE_ANSWERS};
use super::matching::fold;
use super::missed::is_in_vain;
use super::progress::shorten;
use super::scope::unasked;
use crate::live::{Deed, Point};
use crate::shell::Bubble;

/// Until then the question can still be seen in pictures.
const QUESTION_LEAVES: Duration = Duration::from_millis(300);

const EXPLAIN: &str = "henüz tıklanmadı: bunu geri almak zor olabilir. Ekranda yazana bak, kime ne olacağını effect alanına yazıp yeniden çağır";
const ALREADY: &str = "yapılmadı: kişi bunu bu istekte zaten onayladı ve yapıldı. İkinci kez basmak yapılanı geri alabilir. Başka bir şeyi kastettiysen yeri yanlış, görüntüye yeniden bak. Form boşaldıysa gönderilmiş demektir, baştan doldurma. Sıradaki adıma geç, kalmadıysa finish'i çağır. Gerçekten bir kez daha gerekiyorsa yeniden çağır";

const ONCE: &str = "Onaylanan iş yapıldı, yineleme; form boşaldıysa gönderilmiş demektir";

/// Told of a click on a page where nothing is known to be operable.
const NOWHERE: &str = "Ama sayfada orada bilinen bir düğme yok, gerçekten oldu mu diye bak";

/// Told when Enter has not sent anything.
const UNSENT: &str =
    "yazı hâlâ kutuda: Enter göndermedi, yeni satır açtı. Gönderme düğmesine tıkla";

const ROW: &str = "Bulunduğu yer";
const LONGEST_ROW: usize = 60;

/// From here on the judge takes a click for harmful. Joining a voice channel
/// comes close to it.
const HARMFUL: f64 = 0.75;

/// Clicks this close to each other are on the same button.
const SAME_PLACE: f64 = 40.0;

/// What was approved and done. A form that is empty again after it was sent looks
/// to the model as if it was never filled in.
#[derive(Debug, Default)]
pub struct Approved {
    done: Vec<Subject>,
    /// The page was scrolled since, so places tell nothing any more.
    has_scrolled: bool,
    /// The model was told once, and wants it again all the same.
    is_told: bool,
}

/// What the person is asked about.
#[derive(Debug, Clone)]
pub struct Subject {
    name: String,
    /// A button that was pressed may have another name, but is there for the same.
    effect: Option<String>,
    /// Tells things of the same name apart, like the hearts in a list.
    spot: Option<Point>,
}

impl Approved {
    pub fn start_over(&mut self) {
        *self = Self::default();
    }

    pub fn page_scrolled(&mut self) {
        self.has_scrolled = true;
    }

    fn add(&mut self, subject: Subject) {
        self.done.push(subject);
        self.has_scrolled = false;
    }

    /// Whether the model should think again first.
    fn is_again(&mut self, subject: &Subject) -> bool {
        let mut done = self.done.iter();
        let is_again = !self.is_told && done.any(|it| it.is_same(subject, self.has_scrolled));
        self.is_told = is_again;
        is_again
    }
}

impl Subject {
    /// The same button, or the same keys after the same text, is the same thing.
    fn of(deed: &Deed, place: &Surroundings) -> Self {
        let name = match deed {
            Deed::Click { what, .. } => fold(place.found.as_deref().unwrap_or(what)),
            Deed::Press { keys, .. } => {
                let typed = place.typed.as_deref().unwrap_or_default();
                format!("{} {}", keys.join("+"), fold(typed))
            }
            deed => format!("{deed:?}"),
        };
        let effect = match deed {
            Deed::Click { effect, .. } => effect.as_deref().map(fold),
            _ => None,
        };
        let spot = place.spot;
        Self { name, effect, spot }
    }

    fn is_same(&self, other: &Self, has_scrolled: bool) -> bool {
        let is_close = |(a, b): (Point, Point)| (a.0 - b.0).hypot(a.1 - b.1) <= SAME_PLACE;
        let is_there = self.spot.zip(other.spot).is_none_or(is_close);
        let is_name = self.name == other.name;
        let is_effect = self.effect.is_some() && self.effect == other.effect;
        let has_words = |name: &str| name.contains(char::is_alphabetic);
        // Two signs in one place are one button, before and after it was pressed.
        let is_sign = !has_words(&self.name) && !has_words(&other.name);
        is_there && (is_name || is_effect || is_sign)
            || has_scrolled && is_name && has_words(&self.name)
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

    /// Whether the judge takes a click for one that is hard to undo. It only adds to
    /// the rules: it misses some, and must not be talked out of others.
    pub(super) async fn is_harmful(&self, deed: &Deed) -> bool {
        let Deed::Click { what, effect, .. } = deed else {
            return false;
        };
        if !self.judge.is_there() || question_about_click(what, effect.as_deref(), None).is_some() {
            return false;
        }
        let front = self.hand.front_window().await.unwrap_or_default();
        let harm = self.judge.harm(what, effect.as_deref(), &front.class).await;
        harm.is_some_and(|harm| harm >= HARMFUL)
    }

    /// Remembers what the person has agreed to once it has come to something.
    pub(super) async fn note_approved(
        &self,
        subject: Subject,
        place: &Surroundings,
        done: Done,
    ) -> Done {
        let Some(text) = done.text() else {
            return done;
        };
        if subject.spot.is_none() && self.is_unsent(place).await {
            return Done::Said(format!("{text}, ama {UNSENT}"));
        }
        if place.is_nowhere {
            return Done::Said(format!("{text}. {NOWHERE}"));
        }
        if is_in_vain(text) {
            return done;
        }
        self.approved.lock().unwrap().add(subject);
        let text = format!("{text}. {ONCE}");
        match done {
            Done::Worked(_) => Done::Worked(text),
            _ => Done::Said(text),
        }
    }

    async fn is_unsent(&self, place: &Surroundings) -> bool {
        let Some(typed) = place.typed.as_deref().filter(|_| place.in_browser()) else {
            return false;
        };
        let asked = timeout(PAGE_ANSWERS, self.browser.is_unsent(typed));
        matches!(asked.await, Ok(Ok(true)))
    }

    /// Returns what the person agreed to, or nothing when there was no need to
    /// ask. Fails when the person does not want it.
    pub(super) async fn ask_person(
        &self,
        deed: &Deed,
        place: &Surroundings,
        request: &str,
        is_harmful: bool,
    ) -> Result<Option<Subject>> {
        let question = question(deed, place)
            .or_else(|| unasked(deed, place.found.as_deref(), request))
            .or_else(|| question_about_harm(deed).filter(|_| is_harmful));
        let Some(question) = question else {
            return Ok(None);
        };
        let subject = Subject::of(deed, place);
        ensure!(!self.approved.lock().unwrap().is_again(&subject), ALREADY);
        self.overlay
            .show(Bubble::Question(with_row(question, &place.row)));
        self.is_explained.store(false, Ordering::Relaxed);
        let answer = self.consent.wait().await;
        if answer != Answer::Yes {
            self.overlay.show(Bubble::Working(String::new()));
            tokio::time::sleep(QUESTION_LEAVES).await;
        }
        match answer {
            Answer::Yes => Ok(Some(subject)),
            Answer::No => bail!("kişi buna izin vermedi, vazgeç"),
            Answer::Instead(wish) => {
                bail!("yapılmadı, kişi bunun yerine şunu istedi: “{wish}”")
            }
        }
    }
}

fn question_about_harm(deed: &Deed) -> Option<String> {
    let Deed::Click { what, effect, .. } = deed else {
        return None;
    };
    Some(match effect {
        Some(effect) => format!("{}. Yapılsın mı? (“{what}”)", effect.trim_end_matches('.')),
        None => format!("“{what}” tıklansın mı?"),
    })
}

/// The person sees at once when it is the wrong one of a list.
fn with_row(question: String, row: &str) -> String {
    match row.is_empty() {
        true => question,
        false => format!("{question}\n{ROW}: {}", shorten(row, LONGEST_ROW)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subject(name: &str, spot: Point) -> Subject {
        let (name, spot) = (name.to_owned(), Some(spot));
        let effect = None;
        Subject { name, effect, spot }
    }

    #[test]
    fn tells_once_that_something_was_done_already() {
        let mut approved = Approved::default();
        let send = subject("gonder", (50.0, 640.0));
        assert!(!approved.is_again(&send));
        approved.add(send);
        assert!(approved.is_again(&subject("gonder", (54.0, 642.0))));
        assert!(
            !approved.is_again(&subject("gonder", (54.0, 642.0))),
            "the model insists"
        );
        approved.page_scrolled();
        assert!(approved.is_again(&subject("gonder", (54.0, 490.0))));
        approved.start_over();
        assert!(!approved.is_again(&subject("gonder", (54.0, 490.0))));
    }

    #[test]
    fn tells_things_of_the_same_name_apart() {
        let mut approved = Approved::default();
        approved.add(subject("sil", (900.0, 200.0)));
        approved.add(subject("♡", (279.0, 560.0)));
        assert!(!approved.is_again(&subject("sil", (900.0, 260.0))));
        assert!(!approved.is_again(&subject("♡", (588.0, 560.0))));
        approved.page_scrolled();
        assert!(!approved.is_again(&subject("♡", (588.0, 560.0))));
    }

    #[test]
    fn knows_a_button_that_has_changed_its_name() {
        let button = |name: &str, effect: &str| Subject {
            effect: Some(effect.to_owned()),
            ..subject(name, (588.0, 560.0))
        };
        let again = |first: Subject, second: Subject| {
            let mut approved = Approved::default();
            approved.add(first);
            approved.is_again(&second)
        };
        let follow = button("takip et", "ali takip edilir");
        assert!(again(follow, button("takiptesin", "ali takip edilir")));
        // The model takes the heart of one thing for that of another.
        let heart = button("♡", "lamba begenilir");
        assert!(again(heart, button("♥", "semsiye begenilir")));
        let next = button("ileri", "sonraki sayfaya gecer");
        assert!(!again(next, button("ode", "odeme yapilir")));
    }

    #[test]
    fn the_same_text_is_only_sent_once() {
        let press = Deed::Press {
            keys: vec!["enter".into()],
            effect: "gönderir".into(),
        };
        let after = |typed: &str| {
            let typed = Some(typed.to_owned());
            Subject::of(
                &press,
                &Surroundings {
                    typed,
                    ..Surroundings::default()
                },
            )
        };
        let mut approved = Approved::default();
        approved.add(after("selam"));
        assert!(!approved.is_again(&after("nasılsın")));
        assert!(approved.is_again(&after("Selam")));
    }
}
