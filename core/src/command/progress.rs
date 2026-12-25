//! Keeps the model on its way through a request: reminds it of what was done,
//! and notices when it goes round in circles.

use super::effect::loading_keys;
use super::matching::fold;
use super::queue::{Outcome, told};
use crate::live::{Call, Deed, Point};

/// Asks for the end first. Asked for the next step, the model takes one even
/// when nothing is left to do.
const NEXT: &str = "Ekranın şimdiki hâli bu. Önce istenen oldu mu diye bak. Olduysa başka bir şeye dokunmadan finish'i çağır, olmadıysa sıradaki adımı at.";

/// Sent with the picture after each step.
pub fn next(request: &str, call: &Call, outcome: &Outcome) -> String {
    let named = ["what", "effect", "name", "text", "url", "setting", "tab"];
    let subject = named.iter().find_map(|name| call.args[*name].as_str());
    let step = match subject {
        Some(subject) => format!("{} “{subject}”", call.name),
        None => call.name.clone(),
    };
    let result = told(outcome).unwrap_or_else(|reason| format!("olmadı, {reason}"));
    // Repeated, because the model forgets the beginning of long tasks.
    format!(
        "İstek: {}\nSon adım: {step}: {result}\n{NEXT}",
        request.trim()
    )
}

/// Words of requests for more than one thing.
const SEVERAL: [&str; 6] = ["hepsi", "butun", "tum", "haric", "disinda", "ardindan"];

/// Asked once before a request for several things is taken as done: the model
/// tends to stop after the first of them.
pub fn is_all_done(request: &str, apps: &[String]) -> Option<String> {
    let folded = fold(request);
    let mut words = folded.split(|letter: char| !letter.is_alphanumeric());
    let wants_several = words.any(|word| SEVERAL.iter().any(|it| word.starts_with(it)));
    wants_several.then(|| {
        format!(
            "İstek: {}\nŞu an açık uygulamalar: {}.\nKişi birden çok şey istedi. Tek tek bak, hepsi oldu mu? Eksik varsa sıradaki adımı at. Hepsi olduysa finish'i yeniden çağır, yapılamayan varsa answer ile söyle.",
            request.trim(),
            apps.join(", ")
        )
    })
}

/// Clicks this close to each other are meant for the same thing.
const SAME_PLACE: f64 = 0.012;
/// The click on the same thing that is questioned, and the one that is refused.
const QUESTIONED: usize = 3;
const REFUSED: usize = 6;
/// Words of requests that want something done over and over.
const REPEATING: [&str; 10] = [
    "kez", "kere", "defa", "kadar", "hepsi", "tum", "butun", "surekli", "her", "tekrar",
];

/// Words of requests that are about scrolling and nothing else.
const SCROLLING: [&str; 18] = [
    "asagi",
    "asagiya",
    "yukari",
    "yukariya",
    "saga",
    "sola",
    "kaydir",
    "kaydirsana",
    "biraz",
    "daha",
    "in",
    "cik",
    "sayfayi",
    "sayfa",
    "burada",
    "tamam",
    "azicik",
    "simdi",
];

pub const MOVED_ON: &str = "yapılmadı: sen karar verirken ekran değişti, önceki adım geç de olsa işlemiş olabilir. Yeni görüntüye bak";

/// What was done for the current request.
#[derive(Default)]
pub struct Circles {
    clicks: Vec<Point>,
    scrolls: usize,
    /// Keys pressed that make something load.
    keys: Vec<String>,
    /// Looked again before doing something twice. That is done once.
    is_rechecked: bool,
}

impl Circles {
    pub fn start_over(&mut self) {
        *self = Self::default();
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

    /// Returns why a deed is not carried out when it was done often enough.
    pub fn refuse(&mut self, deed: &Deed, request: &str) -> Option<&'static str> {
        self.keys.extend(loading_keys(deed));
        if let Deed::Scroll { .. } = deed {
            self.scrolls += 1;
            return (self.scrolls > scrolls_wanted(request)?)
                .then_some("zaten kaydırıldı, bu kadar yeter. finish'i çağır");
        }
        let Deed::Click { at, .. } = deed else {
            return None;
        };
        self.clicks.push(*at);
        if wants_repetition(request) {
            return None;
        }
        match self
            .clicks
            .iter()
            .filter(|click| is_same(click, at))
            .count()
        {
            QUESTIONED => Some(
                "tıklanmadı: buraya bu istek için zaten 2 kez tıklandı. İstenen olmuş olabilir, görüntüye bak; olduysa finish'i çağır. Olmadıysa başka bir yol dene, mutlaka gerekiyorsa yeniden çağır",
            ),
            REFUSED.. => Some(
                "tıklanmadı: aynı yere tıklayıp duruyorsun. Başka bir şeye dokunma, ne olduğunu finish ile söyle",
            ),
            _ => None,
        }
    }
}

fn is_same(a: &Point, b: &Point) -> bool {
    (a.0 - b.0).abs() < SAME_PLACE && (a.1 - b.1).abs() < SAME_PLACE
}

/// How often a request says to scroll, or nothing when it is about more.
fn scrolls_wanted(request: &str) -> Option<usize> {
    let request = fold(request);
    let words: Vec<&str> = request
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let times = |wanted: &str| words.iter().filter(|word| word.starts_with(wanted)).count();
    words
        .iter()
        .all(|word| SCROLLING.contains(word))
        .then(|| times("kaydir").max(times("daha")).max(1))
}

fn wants_repetition(request: &str) -> bool {
    let request = fold(request);
    let mut words = request.split(|letter: char| !letter.is_alphanumeric());
    request.contains(|letter: char| letter.is_ascii_digit())
        || words.any(|word| REPEATING.contains(&word))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::doer::Done;

    fn click(x: f64, y: f64) -> Deed {
        let args = json!({ "x": x, "y": y, "what": "çarpı" });
        Deed::read(&call("click", args)).unwrap()
    }

    fn call(name: &str, args: serde_json::Value) -> Call {
        let (id, name) = (String::new(), name.to_owned());
        Call { id, name, args }
    }

    #[test]
    fn stops_opening_and_closing_the_same_thing() {
        let mut circles = Circles::default();
        let mut refused = Vec::new();
        for _ in 0..6 {
            refused.push(
                circles
                    .refuse(&click(763.0, 118.0), "öneriyi kapat")
                    .is_some(),
            );
            assert!(
                refused.len() > 2
                    || circles
                        .refuse(&click(719.0, 82.0), "öneriyi kapat")
                        .is_none()
            );
        }
        assert_eq!(refused, [false, false, true, false, false, true]);
        circles.start_over();
        assert!(
            circles
                .refuse(&click(763.0, 118.0), "öneriyi kapat")
                .is_none()
        );
    }

    #[test]
    fn repeats_what_is_meant_to_be_repeated() {
        for request in ["artıya 5 defa bas", "sonuna kadar ilerle", "555 yaz"] {
            let mut circles = Circles::default();
            let mut clicks = (0..9).map(|_| circles.refuse(&click(10.0, 10.0), request));
            assert!(clicks.all(|refusal| refusal.is_none()), "{request}");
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
    fn looks_again_once_before_doing_the_same_twice() {
        let mut circles = Circles::default();
        let menu = click(500.0, 500.0);
        assert!(!circles.is_again(&menu, "menüyü aç"));
        circles.refuse(&menu, "menüyü aç");
        assert!(circles.is_again(&menu, "menüyü aç"));
        assert!(!circles.is_again(&menu, "menüyü aç"));
        let enter = Deed::read(&call(
            "press_keys",
            json!({ "keys": "enter", "effect": "gönderir" }),
        ))
        .unwrap();
        let mut circles = Circles::default();
        assert!(!circles.is_again(&enter, "mesajı gönder"));
        circles.refuse(&enter, "mesajı gönder");
        assert!(circles.is_again(&enter, "mesajı gönder"));
    }

    #[test]
    fn checks_requests_for_several_things() {
        let apps = ["Discord".to_owned(), "Steam".to_owned()];
        let check = is_all_done("Discord hariç açık bütün uygulamaları kapat", &apps).unwrap();
        assert!(check.contains("Discord, Steam"));
        assert!(is_all_done("Discord'u kapat", &apps).is_none());
    }

    #[test]
    fn says_what_was_done_last() {
        let call = call("click", json!({ "x": 1, "y": 1, "what": "Kapat" }));
        let text = next(" menüyü kapat", &call, &Ok(Done::Said("tıklandı".into())));
        assert!(text.starts_with("İstek: menüyü kapat\nSon adım: click “Kapat”: tıklandı\n"));
    }
}
