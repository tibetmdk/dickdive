//! Notices when the model does the same thing over and over.

use super::effect::loading_keys;
use super::matching::fold;
use super::repetition::{scrolls_wanted, wants_repetition};
use crate::live::{Deed, Point};

/// Clicks this close to each other are meant for the same thing.
const SAME_PLACE: f64 = 0.012;
/// After this many clicks on the same thing another one is questioned, or refused.
const QUESTIONED: usize = 2;
const REFUSED: usize = 4;
/// Bringing the same window to the front more often does not help either.
const MOST_OPENED: usize = 2;
pub const MOVED_ON: &str = "yapılmadı: sen karar verirken ekran değişti, önceki adım geç de olsa işlemiş olabilir. Yeni görüntüye bak";

/// What was done for the current request.
#[derive(Default)]
pub struct Circles {
    /// Being done now, or waiting for a closer look.
    attempt: Attempt,
    /// Only those that were carried out. Told of more clicks than there were, the
    /// model takes a switch for turned back and clicks once more.
    clicks: Vec<Point>,
    /// Places where one more click was questioned already.
    questioned: Vec<Point>,
    scrolls: usize,
    /// Keys pressed that make something load.
    keys: Vec<String>,
    /// What was written where.
    written: Vec<(Point, String)>,
    /// Applications that were wanted, as they were called.
    apps: Vec<String>,
    /// Looked again before doing something twice. That is done once.
    is_rechecked: bool,
}

/// It only counts once it has worked out.
#[derive(Default)]
struct Attempt {
    click: Option<Point>,
    keys: Option<String>,
    text: Option<(Point, String)>,
}

impl Circles {
    pub fn start_over(&mut self) {
        *self = Self::default();
    }

    /// Something else is done now than what was waiting.
    pub fn begin(&mut self) {
        self.attempt = Attempt::default();
    }

    /// What was begun has been carried out.
    pub fn done(&mut self) {
        let Attempt { click, keys, text } = std::mem::take(&mut self.attempt);
        self.clicks.extend(click);
        self.keys.extend(keys);
        self.written.extend(text);
    }

    /// Whether something is about to be done a second time, so that it is worth
    /// to look first whether the first time has worked by now.
    pub fn is_again(&mut self, deed: &Deed, request: &str) -> bool {
        let is_again = match deed {
            Deed::Click { at, .. } => self.clicks.iter().any(|click| is_same(click, at)),
            deed => loading_keys(deed).is_some_and(|keys| self.keys.contains(&keys)),
        };
        let is_worth_it = is_again && !self.is_rechecked && !wants_repetition(request);
        self.is_rechecked |= is_worth_it;
        is_worth_it
    }

    /// Remembers the field that something is about to be written into. Clicking
    /// into the same one again is nothing to object to.
    pub fn goes_into(&mut self, field: &Deed) {
        if let Deed::Click { at, .. } = field {
            self.attempt.click = Some(*at);
        }
    }

    /// Returns why a deed is not carried out when it was done often enough.
    pub fn refuse(&mut self, deed: &Deed, request: &str) -> Option<&'static str> {
        if let Deed::Press { keys, .. } = deed
            && (loading_keys(deed).is_some() || has_left_field(keys))
        {
            self.written.clear();
            self.attempt.text = None;
        }
        self.attempt.keys = loading_keys(deed);
        if let Deed::Type { text, .. } = deed {
            // Right after the click into the field.
            let clicked = self.attempt.click.or(self.clicks.last().copied());
            let at = clicked.unwrap_or_default();
            let is_again =
                |(place, before): &(Point, String)| before == text && is_same(place, &at);
            let is_there = self.written.iter().any(is_again) && !wants_repetition(request);
            self.attempt.text = Some((at, text.clone()));
            return is_there.then_some(
                "yazılmadı: bu alana bu istekte aynısı zaten yazıldı. Görüntüye bak, yanlışsa replace ile yaz",
            );
        }
        if let Deed::OpenApp { name } = deed {
            let name = fold(name);
            let times = self.apps.iter().filter(|it| **it == name).count();
            self.apps.push(name);
            return (times >= MOST_OPENED).then_some(
                "bu uygulama bu istekte zaten açılmaya çalışıldı, yeniden deneme. Açılmadıysa bunu finish ile söyle",
            );
        }
        if let Deed::Scroll { .. } = deed {
            self.scrolls += 1;
            return (self.scrolls > scrolls_wanted(request)?)
                .then_some("zaten kaydırıldı, bu kadar yeter. finish'i çağır");
        }
        let Deed::Click { at, .. } = deed else {
            return None;
        };
        self.attempt.click = Some(*at);
        if wants_repetition(request) {
            return None;
        }
        let same = self.clicks.iter().filter(|click| is_same(click, at));
        let is_new = !self.questioned.iter().any(|place| is_same(place, at));
        match same.count() {
            REFUSED.. => Some(
                "tıklanmadı: aynı yere tıklayıp duruyorsun. Başka bir şeye dokunma, ne olduğunu finish ile söyle",
            ),
            QUESTIONED.. if is_new => {
                self.questioned.push(*at);
                Some(
                    "tıklanmadı: buraya bu istek için zaten 2 kez tıklandı. İstenen olmuş olabilir, görüntüye bak; olduysa finish'i çağır. Olmadıysa başka bir yol dene, mutlaka gerekiyorsa yeniden çağır",
                )
            }
            _ => None,
        }
    }
}

/// Marked, or on to the next field: the same may be written there again.
fn has_left_field(keys: &[String]) -> bool {
    keys.join("+") == "ctrl+a" || keys.iter().any(|key| key == "tab")
}

fn is_same(a: &Point, b: &Point) -> bool {
    (a.0 - b.0).abs() < SAME_PLACE && (a.1 - b.1).abs() < SAME_PLACE
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::live::Call;

    fn click(x: f64, y: f64) -> Deed {
        let args = json!({ "x": x, "y": y, "what": "çarpı" });
        Deed::read(&call("click", args)).unwrap()
    }

    fn call(name: &str, args: serde_json::Value) -> Call {
        let (id, name) = (String::new(), name.to_owned());
        Call { id, name, args }
    }

    /// Whether it may be done. If so, it is.
    fn does(circles: &mut Circles, deed: &Deed, request: &str) -> bool {
        circles.begin();
        let is_fine = circles.refuse(deed, request).is_none();
        if is_fine {
            circles.done();
        }
        is_fine
    }

    #[test]
    fn stops_opening_and_closing_the_same_thing() {
        let mut circles = Circles::default();
        let close = click(763.0, 118.0);
        let mut clicked = Vec::new();
        for _ in 0..6 {
            clicked.push(does(&mut circles, &close, "öneriyi kapat"));
            let other = click(719.0, 82.0);
            assert!(clicked.len() > 2 || does(&mut circles, &other, "öneriyi kapat"));
        }
        assert_eq!(clicked, [true, true, false, true, true, false]);
        circles.start_over();
        assert!(does(&mut circles, &close, "öneriyi kapat"));
    }

    #[test]
    fn counts_only_clicks_that_were_carried_out() {
        let mut circles = Circles::default();
        let heart = click(458.0, 778.0);
        // Looked at closely, refused by somebody else, given up.
        for _ in 0..5 {
            circles.begin();
            assert!(circles.refuse(&heart, "beğen").is_none());
        }
        assert!(!circles.is_again(&heart, "beğen"));
        circles.done();
        assert!(circles.is_again(&heart, "beğen"));
    }

    #[test]
    fn repeats_what_is_meant_to_be_repeated() {
        for request in ["artıya 5 defa bas", "sonuna kadar ilerle", "555 yaz"] {
            let mut circles = Circles::default();
            let mut clicks = (0..9).map(|_| does(&mut circles, &click(10.0, 10.0), request));
            assert!(clicks.all(|is_fine| is_fine), "{request}");
        }
    }

    #[test]
    fn scrolls_as_often_as_was_said() {
        let scroll = |circles: &mut Circles, request: &str| {
            let args = json!({ "x": 500, "y": 500, "direction": "down" });
            let deed = Deed::read(&call("scroll", args)).unwrap();
            circles.refuse(&deed, request).is_none()
        };
        for (request, expected) in [
            ("Biraz daha.", 1),
            ("Biraz daha.Biraz daha.", 2),
            ("Aşağı kaydır biraz.", 1),
        ] {
            let mut circles = Circles::default();
            let done = (0..5).filter(|_| scroll(&mut circles, request)).count();
            assert_eq!(done, expected, "{request}");
        }
        let mut circles = Circles::default();
        assert!((0..5).all(|_| scroll(&mut circles, "fiyatını bul")));
    }

    #[test]
    fn writes_the_same_only_once_into_a_field() {
        let mut circles = Circles::default();
        let write = |circles: &mut Circles, text: &str, more: serde_json::Value| {
            let mut args = json!({ "text": text, "x": 500, "y": 500, "what": "Ad" });
            args.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            let deeds = Deed::read_all(&call("type_text", args)).unwrap();
            circles.begin();
            circles.goes_into(&deeds[0]);
            let rest = deeds[1..].iter();
            let refusals: Vec<_> = rest
                .filter_map(|it| circles.refuse(it, "formu doldur"))
                .collect();
            if refusals.is_empty() {
                circles.done();
            }
            refusals.is_empty()
        };
        assert!(write(&mut circles, "Ayşe", json!({})));
        assert!(!write(&mut circles, "Ayşe", json!({})));
        assert!(
            write(&mut circles, "Ayşe", json!({ "replace": true })),
            "that corrects it"
        );
        circles.start_over();
        assert!(write(&mut circles, "selam", json!({ "enter": "gönderir" })));
        assert!(
            write(&mut circles, "selam", json!({ "enter": "gönderir" })),
            "it was sent"
        );
        assert!(write(&mut circles, "a@b.c", json!({})));
        let tab = json!({ "keys": "tab", "effect": "sıradaki alana geçer" });
        let tab = Deed::read(&call("press_keys", tab)).unwrap();
        assert!(does(&mut circles, &tab, "formu doldur"));
        assert!(
            write(&mut circles, "a@b.c", json!({})),
            "the second field wants the same"
        );
    }

    #[test]
    fn looks_again_once_before_doing_the_same_twice() {
        let mut circles = Circles::default();
        let menu = click(500.0, 500.0);
        assert!(!circles.is_again(&menu, "menüyü aç"));
        does(&mut circles, &menu, "menüyü aç");
        assert!(circles.is_again(&menu, "menüyü aç"));
        assert!(!circles.is_again(&menu, "menüyü aç"));
        let enter = Deed::read(&call(
            "press_keys",
            json!({ "keys": "enter", "effect": "gönderir" }),
        ))
        .unwrap();
        let mut circles = Circles::default();
        assert!(!circles.is_again(&enter, "mesajı gönder"));
        does(&mut circles, &enter, "mesajı gönder");
        assert!(circles.is_again(&enter, "mesajı gönder"));
    }
}
