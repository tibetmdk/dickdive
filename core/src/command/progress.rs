//! Keeps the model on its way through a request: reminds it of what was done,
//! and notices when it goes round in circles.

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

/// Clicks this close to each other are meant for the same thing.
const SAME_PLACE: f64 = 0.012;
/// The click on the same thing that is questioned, and the one that is refused.
const QUESTIONED: usize = 3;
const REFUSED: usize = 6;
/// Words of requests that want something done over and over.
const REPEATING: [&str; 10] = [
    "kez", "kere", "defa", "kadar", "hepsi", "tum", "butun", "surekli", "her", "tekrar",
];

/// The clicks of the current request.
#[derive(Default)]
pub struct Circles(Vec<Point>);

impl Circles {
    pub fn start_over(&mut self) {
        self.0.clear();
    }

    /// Returns why a deed is not carried out when it was done often enough.
    pub fn refuse(&mut self, deed: &Deed, request: &str) -> Option<&'static str> {
        let Deed::Click { at, .. } = deed else {
            return None;
        };
        self.0.push(*at);
        if wants_repetition(request) {
            return None;
        }
        let is_same =
            |(x, y): &&Point| (x - at.0).abs() < SAME_PLACE && (y - at.1).abs() < SAME_PLACE;
        match self.0.iter().filter(is_same).count() {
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
    fn says_what_was_done_last() {
        let call = call("click", json!({ "x": 1, "y": 1, "what": "Kapat" }));
        let text = next(" menüyü kapat", &call, &Ok(Done::Said("tıklandı".into())));
        assert!(text.starts_with("İstek: menüyü kapat\nSon adım: click “Kapat”: tıklandı\n"));
    }
}
