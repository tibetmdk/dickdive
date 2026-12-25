//! Keeps the model on its way through a request: reminds it of what was asked for
//! and of what it has done.

use super::matching::fold;
use super::queue::{Outcome, told};
use crate::live::{Call, Deed};

/// Asks for the end first. Asked for the next step, the model takes one even
/// when nothing is left to do.
const NEXT: &str = "Ekranın şimdiki hâli bu. Önce istenen oldu mu diye bak. Olduysa başka bir şeye dokunmadan finish'i çağır, olmadıysa sıradaki adımı at. Yapıldığı yazan adımı yineleme.";

/// This many of the latest steps are told. Those before hardly matter any more.
const TOLD: usize = 10;
const LONGEST: usize = 330;

/// What was done for the current request. The model forgets the beginning of long
/// tasks, and then does it once more.
#[derive(Default)]
pub struct Steps(Vec<String>);

impl Steps {
    pub fn start_over(&mut self) {
        self.0.clear();
    }

    pub fn add(&mut self, call: &Call, outcome: &Outcome) {
        self.0.push(shorten(&describe(call, outcome), LONGEST));
    }

    /// Sent with the picture after each step.
    pub fn next(&self, request: &str) -> String {
        format!("{}\n{NEXT}", self.so_far(request))
    }

    pub fn all(&self) -> &[String] {
        &self.0
    }

    /// What was asked for, and what has come of it.
    pub fn so_far(&self, request: &str) -> String {
        let request = format!("İstek: {}", request.trim());
        if self.0.is_empty() {
            return request;
        }
        let first = self.0.len().saturating_sub(TOLD);
        let steps = self.0.iter().enumerate().skip(first);
        let lines: Vec<String> = steps.map(|(at, it)| format!("{}. {it}", at + 1)).collect();
        format!(
            "{request}\nŞimdiye kadar yaptıkların:\n{}",
            lines.join("\n")
        )
    }
}

fn describe(call: &Call, outcome: &Outcome) -> String {
    let named = |name: &str| call.args[name].as_str().unwrap_or_default();
    let result = match told(outcome) {
        Ok(done) => done,
        Err(reason) => {
            let subject = ["what", "name", "words", "url", "setting", "keys", "text"];
            let subject = subject.iter().map(|it| named(it)).find(|it| !it.is_empty());
            return format!(
                "{} “{}” olmadı: {reason}",
                call.name,
                subject.unwrap_or_default()
            );
        }
    };
    // Whatever the screen did is told after what was done.
    let screen = result.strip_prefix("yapıldı").unwrap_or_default();
    match call.name.as_str() {
        // Chosen from a list instead.
        "type_text" if !result.starts_with("yapıldı") => result,
        "type_text" => {
            let into = match named("what") {
                "" => String::new(),
                what => format!("“{what}” alanına "),
            };
            let entered = match named("enter") {
                _ if !has_entered(call) => String::new(),
                effect => format!(", enter'a basıldı ({effect}), ayrıca düğmeye basma"),
            };
            format!("{into}“{}” yazıldı{entered}{screen}", named("text"))
        }
        "press_keys" => {
            format!(
                "{} tuşuna basıldı ({}){screen}",
                named("keys"),
                named("effect")
            )
        }
        "scroll" if result == "yapıldı" => match named("direction") {
            "up" => "yukarı kaydırıldı".to_owned(),
            _ => "aşağı kaydırıldı".to_owned(),
        },
        "drag" => format!("sürüklendi: {}", named("what")),
        "open_address" => format!("{} açıldı", named("url")),
        "wait" => "beklendi".to_owned(),
        // These say themselves what they did.
        _ => result,
    }
}

fn has_entered(call: &Call) -> bool {
    let is_press = |deed: &Deed| matches!(deed, Deed::Press { keys, .. } if keys == &["enter"]);
    Deed::read_all(call).is_ok_and(|deeds| deeds.last().is_some_and(is_press))
}

pub fn shorten(text: &str, longest: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(longest) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line,
    }
}

/// Words of requests for more than one thing.
const SEVERAL: [&str; 6] = ["hepsi", "butun", "tum", "haric", "disinda", "ardindan"];

/// Asked once before a request for several things is taken as done: the model
/// tends to stop after the first of them.
pub fn is_all_done(request: &str, apps: &[String]) -> Option<String> {
    let folded = fold(request);
    let mut words = folded.split(|letter: char| !letter.is_alphanumeric());
    let wants_several = words.any(|word| SEVERAL.iter().any(|it| word.starts_with(it)));
    wants_several.then(|| ask_for_all(request, apps))
}

pub fn ask_for_all(request: &str, apps: &[String]) -> String {
    format!(
        "İstek: {}\nŞu an açık uygulamalar: {}.\nKişi birden çok şey istedi. Tek tek bak, hepsi oldu mu? Eksik varsa sıradaki adımı at. Hepsi olduysa finish'i yeniden çağır, yapılamayan varsa answer ile söyle.",
        request.trim(),
        apps.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::command::doer::Done;

    fn call(name: &str, args: serde_json::Value) -> Call {
        let (id, name) = (String::new(), name.to_owned());
        Call { id, name, args }
    }

    #[test]
    fn tells_what_was_done_so_far() {
        let mut steps = Steps::default();
        let done = |text: &str| Ok(Done::Said(text.to_owned()));
        let click = call("click", json!({ "x": 1, "y": 1, "what": "Ad" }));
        steps.add(&click, &done("“Ad” tıklandı, ekran değişti"));
        steps.add(
            &call("type_text", json!({ "text": "Ayşe" })),
            &done("yapıldı"),
        );
        let keys = json!({ "keys": "enter", "effect": "gönderir" });
        steps.add(&call("press_keys", keys), &Err("kişi istemedi".into()));
        let text = steps.next(" formu doldur");
        assert!(text.starts_with(
            "İstek: formu doldur\nŞimdiye kadar yaptıkların:\n1. “Ad” tıklandı, ekran değişti\n2. “Ayşe” yazıldı\n3. press_keys “enter” olmadı: kişi istemedi\nEkranın"
        ));
        steps.start_over();
        assert_eq!(steps.so_far("yeni"), "İstek: yeni");
    }

    #[test]
    fn tells_only_the_latest_of_many_steps() {
        let mut steps = Steps::default();
        for number in 1..=14 {
            let step = call(
                "type_text",
                json!({ "text": format!("{number} {}", "uzun ".repeat(80)) }),
            );
            steps.add(&step, &Ok(Done::Said("yapıldı".into())));
        }
        let text = steps.so_far("yaz");
        assert!(!text.contains("4. “4") && text.contains("5. “5") && text.contains("14. “14"));
        assert!(text.lines().all(|line| line.chars().count() < 350));
    }

    #[test]
    fn checks_requests_for_several_things() {
        let apps = ["Discord".to_owned(), "Steam".to_owned()];
        let check = is_all_done("Discord hariç açık bütün uygulamaları kapat", &apps).unwrap();
        assert!(check.contains("Discord, Steam"));
        assert!(is_all_done("Discord'u kapat", &apps).is_none());
    }
}
