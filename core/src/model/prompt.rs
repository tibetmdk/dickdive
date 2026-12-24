//! What the model is told.

use std::fmt::Write;

use crate::browser::{Element, Snapshot};

const MAX_ELEMENTS: usize = 300;
const INSTRUCTIONS: &str = include_str!("instructions.txt");

/// An earlier request and how it was answered.
#[derive(Debug, Clone)]
pub struct Exchange {
    pub request: String,
    pub answer: String,
}

/// Everything the model needs to know to decide what to do next.
pub struct Situation<'a> {
    pub request: &'a str,
    /// What has been done for this request so far.
    pub progress: &'a [String],
    pub history: &'a [Exchange],
    /// Missing when the page cannot be read.
    pub snapshot: Option<&'a Snapshot>,
}

pub struct Prompt {
    pub instructions: &'static str,
    pub message: String,
}

impl Prompt {
    pub fn new(situation: &Situation) -> Self {
        let mut message = String::new();
        if !situation.history.is_empty() {
            message.push_str("ÖNCEKİ KONUŞMA:\n");
            for Exchange { request, answer } in situation.history {
                let _ = writeln!(message, "Kullanıcı: {request}\nSen: {answer}");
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
        }
        let _ = write!(message, "İSTEK: {}", situation.request);
        Self {
            instructions: INSTRUCTIONS,
            message,
        }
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
    let named = |element: &&Element| !element.name.is_empty() && !element.disabled;
    for element in snapshot.elements.iter().filter(named).take(MAX_ELEMENTS) {
        let Element {
            reference,
            role,
            name,
            ..
        } = element;
        let place = if element.offscreen {
            " (ekran dışı)"
        } else {
            ""
        };
        let _ = writeln!(message, "{reference} {role} {name}{place}");
    }
    let _ = writeln!(message, "METİN: {}", snapshot.text);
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
            ],
        }))
        .unwrap();
        let exchange = Exchange {
            request: "selam".into(),
            answer: "Merhaba".into(),
        };

        let prompt = Prompt::new(&Situation {
            request: "kaydet",
            progress: &["ornek.com açıldı".into()],
            history: &[exchange],
            snapshot: Some(&snapshot),
        });

        let expected = "\
ÖNCEKİ KONUŞMA:
Kullanıcı: selam
Sen: Merhaba
SAYFA: Hesap
ADRES: https://ornek.com/hesap
ÖĞELER:
7 button Kaydet
9 link Yardım (ekran dışı)
METİN: Hoş geldin
YAPILANLAR:
- ornek.com açıldı
İSTEK: kaydet";
        assert_eq!(prompt.message, expected);
    }
}
