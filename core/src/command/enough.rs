//! Judges whether what was done is all that was asked for. The model says so too,
//! but it is quick to call the first of several steps the last one.

use super::matching::fold;
use crate::aim::is_same_word;
use crate::live::{Call, Deed};

/// Words of requests that want to be told something.
const ASKING: [&str; 24] = [
    "kac", "kacta", "ne", "neler", "nerede", "nereye", "nasil", "neden", "niye", "hangi",
    "hangisi", "kim", "kimin", "mi", "mu", "soyle", "oku", "anlat", "acikla", "ozetle", "hesapla",
    "goster", "bak", "kontrol",
];

/// Between two things to do.
const BETWEEN: [&str; 5] = ["ve", "sonra", "ardindan", "ayrica", "de"];

/// They say what to do, but not to what. All others have to turn up in a step.
const PLAIN: [&str; 25] = [
    "bir", "bu", "su", "o", "lutfen", "hemen", "simdi", "tamam", "yap", "ac", "kapat", "bas",
    "tikla", "git", "gir", "sec", "yaz", "yazip", "ara", "arat", "isaretle", "koy", "getir",
    "olsun", "ekle",
];

/// Who asks for a single thing to be set or opened needs no more words than this.
const SHORT: usize = 5;

/// `done` are the steps that were carried out for the request.
pub fn is_enough(request: &str, done: &[Call]) -> bool {
    let request = fold(request);
    let words = words_of(&request);
    let Some(last) = done.last() else {
        return false;
    };
    if words.is_empty() || request.contains('?') || words.iter().any(|it| ASKING.contains(it)) {
        return false;
    }
    let things = count_things(&request);
    if done.iter().map(worth).sum::<usize>() < things {
        return false;
    }
    match last.name.as_str() {
        // Their names are not those that people use, but there is little to mix up.
        "set_system" | "set_media" | "open_app" => words.len() <= SHORT * things,
        _ => {
            let touched = fold(&done.iter().map(touched_by).collect::<Vec<_>>().join(" "));
            let touched = words_of(&touched);
            let mut wanted = words
                .iter()
                .filter(|it| !PLAIN.contains(it) && !BETWEEN.contains(it));
            wanted.all(|word| touched.iter().any(|other| is_same_word(word, other)))
        }
    }
}

fn words_of(text: &str) -> Vec<&str> {
    let words = text.split(|letter: char| !letter.is_alphanumeric());
    words.filter(|word| !word.is_empty()).collect()
}

/// "Basıp ekle" and "bas, sonra ekle" are two things each.
fn count_things(request: &str) -> usize {
    let mut count = 0;
    let mut is_new = true;
    for part in request.split_whitespace() {
        let word = part.trim_matches(|letter: char| !letter.is_alphanumeric());
        if BETWEEN.contains(&word) {
            is_new = true;
            continue;
        }
        count += usize::from(is_new);
        let goes_on = word.len() > 3 && (word.ends_with("ip") || word.ends_with("up"));
        is_new = goes_on || part.ends_with([',', '.', ';']);
    }
    count
}

/// Writing into a field and sending it are two things done at once.
fn worth(call: &Call) -> usize {
    Deed::read_all(call).map_or(1, |deeds| deeds.len().min(2))
}

/// What a step was done to, as the model calls it. What it says about the effect
/// does not count for a click: it likes to name there what it is still up to.
fn touched_by(call: &Call) -> String {
    let named = |name: &str| call.args[name].as_str().unwrap_or_default();
    match call.name.as_str() {
        "press_keys" => named("effect").to_owned(),
        _ => format!("{} {}", named("what"), named("text")),
    }
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use serde_json::{Value, json};

    use super::*;

    fn done(steps: &[(&str, Value)]) -> Vec<Call> {
        let call = |(name, args): &(&str, Value)| Call {
            id: String::new(),
            name: (*name).to_owned(),
            args: args.clone(),
        };
        steps.iter().map(call).collect()
    }

    fn click(what: &str, effect: &str) -> (&'static str, Value) {
        let args = json!({ "x": 1, "y": 1, "small": true, "what": what, "effect": effect });
        ("click", args)
    }

    #[test]
    fn simple_requests_are_over_at_once() {
        let volume = ("set_system", json!({ "setting": "volume", "value": "30" }));
        let app = ("open_app", json!({ "name": "org.gnome.Calculator" }));
        let search =
            json!({ "x": 1, "y": 1, "what": "Arama kutusu", "text": "lamba", "enter": "arar" });
        for (request, step) in [
            ("Bilgisayarın sesini 30 yap", volume),
            ("hesap makinesini aç", app),
            ("Siyah kupayı beğen", click("Siyah kupa beğen kalbi", "")),
            ("Arama kutusuna lamba yazıp ara", ("type_text", search)),
        ] {
            assert!(is_enough(request, &done(&[step])), "{request}");
        }
    }

    #[test]
    fn the_first_of_several_steps_is_not_the_last() {
        // The model has called all of these the last step.
        let menu = click("üç nokta", "Yeşil çanta listeye eklenir");
        let request = "Yeşil çantanın üç noktasına basıp listeye ekle";
        assert!(!is_enough(request, &done(&[menu])));
        let gear = click("Ayarlar simgesi", "");
        for request in [
            "Bu sitenin ayarlarından parlaklığı 80 yap ve kaydet",
            "ayarlardan karanlık temayı seç",
        ] {
            assert!(!is_enough(request, &done(from_ref(&gear))), "{request}");
        }
        let app = ("open_app", json!({ "name": "Spotify" }));
        for request in [
            "Spotify'ı aç, lofi çal",
            "spotify uygulamasını aç lofi listemi bul çal",
        ] {
            assert!(!is_enough(request, &done(from_ref(&app))), "{request}");
        }
        assert!(!is_enough("sesi kıs", &[]));
    }

    #[test]
    fn all_of_several_things_count() {
        let volume = ("set_system", json!({ "setting": "volume", "value": "20" }));
        let dark = (
            "set_system",
            json!({ "setting": "dark_mode", "value": "off" }),
        );
        let request = "Sesi 20 yap, sonra karanlık modu kapat";
        assert!(!is_enough(request, &done(from_ref(&volume))));
        assert!(is_enough(request, &done(&[volume, dark])));
    }

    #[test]
    fn questions_want_an_answer() {
        let sum = ("type_text", json!({ "text": "47*6", "enter": "hesaplar" }));
        for request in ["47 çarpı 6 kaç söyle", "ışık açık mı", "Saat kaçta?", ""] {
            assert!(!is_enough(request, &done(from_ref(&sum))), "{request}");
        }
    }
}
