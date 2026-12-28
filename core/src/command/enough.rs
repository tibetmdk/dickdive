//! Judges whether what was done is all that was asked for. The model says so too,
//! but it is quick to call the first of several steps the last one.

use serde_json::Value;

use super::matching::{fold, words_of};
use super::questions::asks_something;
use crate::aim::{is_kind, is_same_word};
use crate::live::{Call, Deed};

/// Between two things to do.
const BETWEEN: [&str; 5] = ["ve", "sonra", "ardindan", "ayrica", "de"];

/// They say what to do, but not to what. The others have to turn up in the last step.
const PLAIN: [&str; 27] = [
    "bir", "bu", "su", "o", "lutfen", "hemen", "simdi", "tamam", "yap", "ac", "kapat", "bas",
    "tikla", "git", "gir", "sec", "yaz", "yazip", "ara", "arat", "arama", "aramaya", "isaretle",
    "koy", "getir", "olsun", "ekle",
];

/// The same, asked politely: "açar mısın".
const POLITE: [&str; 21] = [
    "misin",
    "misiniz",
    "musun",
    "musunuz",
    "yapar",
    "acar",
    "kapatir",
    "basar",
    "tiklar",
    "gider",
    "girer",
    "secer",
    "yazar",
    "arar",
    "aratir",
    "isaretler",
    "koyar",
    "getirir",
    "ekler",
    "acabilir",
    "kapatabilir",
];

/// Who asks for a single thing to be set or opened needs no more words than this.
const SHORT: usize = 5;

/// `done` are the steps that were carried out for the request.
pub fn is_enough(request: &str, done: &[Call]) -> bool {
    let request = fold(request);
    let things = things_in(&request);
    let words = things.concat();
    let Some(last) = done.last() else {
        return false;
    };
    if words.is_empty() || asks_something(&request) {
        return false;
    }
    if done.iter().map(worth).sum::<usize>() < things.len() {
        return false;
    }
    match last.name.as_str() {
        // Their names are not those that people use, but there is little to mix up.
        "set_system" | "set_media" | "open_app" | "move_app" | "close_app" => {
            words.len() <= SHORT * things.len()
        }
        _ => {
            let touched = fold(&touched_by(last));
            let touched = words_of(&touched);
            let is_touched = |word: &&str| touched.iter().any(|it| is_same_word(word, it));
            // "Ara" and "beğen" alone do not tell what.
            let mut last_named = things.iter().rev().map(|thing| named_in(thing));
            let last_named = last_named.find(|words| !words.is_empty());
            last_named.is_some_and(|words| words.iter().all(is_touched))
        }
    }
}

/// The last of several things to do, when no step had to do with it. The model
/// tends to forget that one.
pub fn left_out(request: &str, done: &[Call]) -> Option<String> {
    if asks_something(request) {
        return None;
    }
    let request = fold(request);
    let things = things_in(&request);
    let last = things.last().filter(|_| things.len() > 1)?;
    if last.last().is_some_and(|word| is_forbidding(word)) {
        return None;
    }
    let steps: Vec<String> = done.iter().map(said_of).collect();
    let steps = fold(&steps.join(" "));
    let steps = words_of(&steps);
    let named = named_in(last);
    let is_touched = |word: &&str| steps.iter().any(|it| is_same_word(word, it));
    (!named.is_empty() && !named.iter().any(is_touched)).then(|| last.join(" "))
}

/// "Ama gönderme" is nothing to do.
fn is_forbidding(word: &str) -> bool {
    word.len() > 4 && (word.ends_with("me") || word.ends_with("ma"))
}

fn named_in<'a>(thing: &[&'a str]) -> Vec<&'a str> {
    let named = thing
        .iter()
        .filter(|word| !PLAIN.contains(word) && !POLITE.contains(word) && !is_kind(word));
    named.copied().collect()
}

/// The words of each thing to do. "Basıp ekle" and "bas, sonra ekle" are two.
fn things_in(request: &str) -> Vec<Vec<&str>> {
    let goes_on = |word: &str| word.len() > 3 && (word.ends_with("ip") || word.ends_with("up"));
    let mut things = Vec::new();
    let mut thing = Vec::new();
    for part in request.split_whitespace() {
        // "YouTube'u" is about YouTube.
        let words = words_of(part.split(['\'', '’']).next().unwrap_or_default());
        let is_between = words.len() == 1 && BETWEEN.contains(&words[0]);
        let ends = is_between
            || part.ends_with([',', '.', ';'])
            || words.last().is_some_and(|word| goes_on(word));
        if !is_between {
            thing.extend(words);
        }
        if ends {
            things.push(std::mem::take(&mut thing));
        }
    }
    things.push(thing);
    things.retain(|thing| !thing.is_empty());
    things
}

/// Writing into a field and sending it are two things done at once.
fn worth(call: &Call) -> usize {
    match Deed::read_all(call).as_deref() {
        Ok([Deed::Fill { fields }]) => fields.len(),
        Ok(deeds) => deeds.len().min(2),
        Err(_) => 1,
    }
}

/// What a step was done to, as the model calls it. What it says about the effect
/// does not count for a click: it likes to name there what it is still up to.
fn touched_by(call: &Call) -> String {
    let named = |name: &str| call.args[name].as_str().unwrap_or_default();
    match call.name.as_str() {
        "press_keys" => named("effect").to_owned(),
        "open_address" => named("url").to_owned(),
        "fill_form" => said_of(call),
        _ => format!("{} {}", named("what"), named("text")),
    }
}

/// All that the model says about a step.
fn said_of(call: &Call) -> String {
    fn collect(value: &Value, texts: &mut Vec<String>) {
        match value {
            Value::String(text) => texts.push(text.clone()),
            Value::Array(values) => values.iter().for_each(|it| collect(it, texts)),
            Value::Object(values) => values.values().for_each(|it| collect(it, texts)),
            _ => {}
        }
    }
    let mut texts = Vec::new();
    collect(&call.args, &mut texts);
    if call.name == "move_app" {
        // Nobody asks for "right" in Turkish.
        let to = match call.args["to"].as_str() {
            Some("left") => "sol",
            Some("right") => "sağ",
            Some("main") => "ana",
            _ => "öteki",
        };
        texts.push(format!("{to} ekran taşı"));
    }
    texts.join(" ")
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use serde_json::json;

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
        let window = ("move_app", json!({ "name": "Brave", "to": "main" }));
        let search =
            json!({ "x": 1, "y": 1, "what": "Arama kutusu", "text": "lamba", "enter": "arar" });
        let site = (
            "open_address",
            json!({ "url": "https://www.youtube.com/results?search_query=lofi" }),
        );
        for (request, step) in [
            ("YouTube'u aç", site.clone()),
            ("YouTube'u açar mısın?", site.clone()),
            ("youtube'dan lofi aç", site),
            ("Bilgisayarın sesini 30 yap", volume),
            ("hesap makinesini aç", app),
            ("Brave'i ana ekranıma taşır mısın?", window),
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
        let add = click("Sepete ekle", "Kırmızı kalem sepete eklenir, sepet açılır");
        let request = "Kırmızı kalemi sepete ekle ve sepeti aç";
        assert!(!is_enough(request, &done(from_ref(&add))));
        let cookies = click("Kapat düğmesi", "");
        assert!(!is_enough(
            request,
            &done(&[cookies, click("Siparişlerim", "Sepet açılır")])
        ));
    }

    #[test]
    fn a_window_that_was_moved_is_not_moved_again() {
        // The model gave way and opened another application to move that.
        let request = "Bu kod düzenleyici uygulamayı sol ekranımda duranı. Sağ ekrana taşır mısın?";
        let moved = ("move_app", json!({ "name": "Shellroom", "to": "right" }));
        assert_eq!(left_out(request, &done(&[moved])), None);
        let opened = ("open_app", json!({ "name": "Shellroom" }));
        assert!(left_out(request, &done(&[opened])).is_some());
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
        let add = click("Sepete ekle", "");
        let request = "Kırmızı kalemi sepete ekle ve sepeti aç";
        assert!(is_enough(request, &done(&[add, click("sepet", "")])));
        let menu = click("üç nokta", "");
        let request = "Yeşil çantanın üç noktasına basıp listeye ekle";
        assert!(is_enough(
            request,
            &done(&[menu, click("Listeye ekle", "")])
        ));
    }

    #[test]
    fn notices_what_was_left_out() {
        let open = click("Spor Salonu", "Spor salonunun postası açılır");
        let request = "Spor salonunun postasını açıp en alttan abonelikten çık";
        let left = left_out(request, &done(from_ref(&open)));
        assert_eq!(left.as_deref(), Some("en alttan abonelikten cik"));
        let leave = click("Abonelikten çık", "");
        assert_eq!(left_out(request, &done(&[open.clone(), leave])), None);
        // One thing, or nothing to tell it by.
        assert_eq!(left_out("Spor salonunun postasını aç", &[]), None);
        assert_eq!(left_out("lamba yazıp ara", &done(from_ref(&open))), None);
        let draft = "Yeni posta hazırla, konu Toplantı. Ama gönderme";
        assert_eq!(left_out(draft, &done(from_ref(&open))), None);
        let question = "En yüksek fatura hangisi, kaç lira?";
        assert_eq!(left_out(question, &done(from_ref(&open))), None);
    }

    #[test]
    fn politeness_does_not_make_the_first_step_the_last() {
        let play = click("Play düğmesi", "");
        let request = "Gözlük olan videoyu açar mısın?";
        assert!(!is_enough(request, &done(from_ref(&play))));
        let kupa = click("Siyah kupa", "");
        assert!(!is_enough("Siyah kupayı siler misin?", &done(&[kupa])));
    }

    #[test]
    fn questions_want_an_answer() {
        let sum = ("type_text", json!({ "text": "47*6", "enter": "hesaplar" }));
        for request in ["47 çarpı 6 kaç söyle", "ışık açık mı", "Saat kaçta?", ""] {
            assert!(!is_enough(request, &done(from_ref(&sum))), "{request}");
        }
    }
}
