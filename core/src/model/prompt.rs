//! What the model is told.

use std::fmt::Write;

use crate::browser::{Element, Screenshot, Snapshot};

const MAX_ELEMENTS: usize = 300;
const INSTRUCTIONS: &str = include_str!("instructions.txt");

/// An earlier request and what came of it. Deeds and words are kept apart,
/// because the model otherwise starts to write reports instead of acting.
#[derive(Debug, Clone)]
pub struct Exchange {
    pub request: String,
    pub done: Vec<String>,
    pub said: String,
}

/// Everything the model needs to know to decide what to do next.
pub struct Situation<'a> {
    pub request: &'a str,
    /// What has been done for this request so far.
    pub progress: &'a [String],
    pub history: &'a [Exchange],
    /// Missing when the page cannot be read.
    pub snapshot: Option<&'a Snapshot>,
    /// Only there when the model asked for it.
    pub screenshot: Option<Screenshot>,
}

pub struct Prompt {
    pub instructions: &'static str,
    pub message: String,
    pub screenshot: Option<Screenshot>,
}

impl Prompt {
    pub fn new(situation: Situation) -> Self {
        let mut message = String::new();
        if !situation.history.is_empty() {
            message.push_str("ÖNCEKİ KONUŞMA:\n");
            for exchange in situation.history {
                recount(&mut message, exchange);
            }
        }
        match situation.snapshot {
            Some(snapshot) => describe(&mut message, snapshot),
            None => message.push_str("Açık sayfa okunamıyor.\n"),
        }
        if !situation.progress.is_empty() {
            message.push_str("YAPILANLAR:\n");
            for line in situation.progress {
                let _ = writeln!(message, "- {line}");
            }
            // Said only here: as a general rule, it made the model skip the work.
            message.push_str("Bunlar isteği tamamladıysa yalnızca \"Tamam.\" yaz.\n");
        }
        let _ = write!(message, "İSTEK: {}", situation.request);
        Self {
            instructions: INSTRUCTIONS,
            message,
            screenshot: situation.screenshot,
        }
    }
}

fn recount(message: &mut String, exchange: &Exchange) {
    let _ = writeln!(message, "Kullanıcı: {}", exchange.request);
    if !exchange.done.is_empty() {
        let _ = writeln!(message, "(İşlem yapıldı: {})", exchange.done.join("; "));
    }
    if !exchange.said.is_empty() {
        let _ = writeln!(message, "Sen: {}", exchange.said);
    }
}

fn describe(message: &mut String, snapshot: &Snapshot) {
    let page = &snapshot.page;
    let _ = writeln!(
        message,
        "SAYFA: {}\nADRES: {}",
        page.title,
        without_query(&page.url)
    );
    message.push_str("ÖĞELER:\n");
    for element in listed(snapshot) {
        let Element {
            reference,
            role,
            name,
            ..
        } = element;
        let place = match element {
            Element {
                offscreen: true, ..
            } => " (ekran dışı)",
            Element { hidden: true, .. } => " (gizli)",
            _ => "",
        };
        let _ = writeln!(message, "{reference} {role} {name}{place}");
    }
    let _ = writeln!(message, "METİN: {}", snapshot.text);
}

/// Whether the page has yet to show anything worth asking the model about.
pub fn is_blank(snapshot: &Snapshot) -> bool {
    listed(snapshot).next().is_none()
}

/// The elements the model gets to see, and may therefore choose from.
pub fn listed(snapshot: &Snapshot) -> impl Iterator<Item = &Element> {
    let usable = |element: &&Element| !element.name.is_empty() && !element.disabled;
    snapshot.elements.iter().filter(usable).take(MAX_ELEMENTS)
}

/// Queries and fragments can carry session tokens, so they are never sent.
fn without_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn describes_the_situation_without_secrets_in_the_address() {
        let rect = json!({ "x": 0, "y": 0, "width": 9, "height": 9 });
        let snapshot: Snapshot = serde_json::from_value(json!({
            "page": { "id": "a", "url": "https://ornek.com/hesap?token=gizli#x", "title": "Hesap" },
            "text": "Hoş geldin",
            "layout": { "zoom": 1, "height": 600 },
            "elements": [
                { "ref": 7, "role": "button", "name": "Kaydet", "rect": rect },
                { "ref": 8, "role": "button", "name": "", "rect": rect },
                { "ref": 9, "role": "link", "name": "Yardım", "rect": rect, "offscreen": true },
                { "ref": 10, "role": "button", "name": "Duraklat", "rect": rect, "hidden": true },
            ],
        }))
        .unwrap();
        let exchange = Exchange {
            request: "selam".into(),
            done: vec!["“Ara” tıklandı".into()],
            said: "Merhaba".into(),
        };

        let prompt = Prompt::new(Situation {
            request: "kaydet",
            progress: &["ornek.com açıldı".into()],
            history: &[exchange],
            snapshot: Some(&snapshot),
            screenshot: None,
        });

        let expected = "\
ÖNCEKİ KONUŞMA:
Kullanıcı: selam
(İşlem yapıldı: “Ara” tıklandı)
Sen: Merhaba
SAYFA: Hesap
ADRES: https://ornek.com/hesap
ÖĞELER:
7 button Kaydet
9 link Yardım (ekran dışı)
10 button Duraklat (gizli)
METİN: Hoş geldin
YAPILANLAR:
- ornek.com açıldı
Bunlar isteği tamamladıysa yalnızca \"Tamam.\" yaz.
İSTEK: kaydet";
        assert_eq!(prompt.message, expected);
    }
}
