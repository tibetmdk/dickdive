//! Decides which clicks need the person's word, and what they are told about them.

use super::matching::fold;
use super::risk::is_risky_name;

/// Clicking into one of these sends nothing yet, whatever it is there to send.
const FIELDS: [&str; 7] = [
    "alani", "alanina", "kutusu", "kutusuna", "field", "input", "textbox",
];
/// What the fields of chat programs say in them: "#genel kanalına mesaj gönder".
const PROMPTS: [&str; 4] = [
    "kanalina mesaj",
    "kullanicisina mesaj",
    "message #",
    "message @",
];

/// Returns the question to ask before a click. The button may only say "At", so
/// it is told as well what comes of it.
pub fn question_about_click(
    what: &str,
    effect: Option<&str>,
    found: Option<&str>,
) -> Option<String> {
    let is_risky = |name: &str| is_risky_name(name) && !is_field(name);
    let does_harm = effect.is_some_and(is_risky_name) && !is_field(what);
    if !(is_risky(what) || does_harm || found.is_some_and(is_risky)) {
        return None;
    }
    let name = found.filter(|name| !name.trim().is_empty()).unwrap_or(what);
    Some(match effect {
        Some(effect) => format!(
            "{}. Yapılsın mı? (“{name}” düğmesi)",
            effect.trim_end_matches('.')
        ),
        None => format!("“{name}” tıklansın mı?"),
    })
}

fn is_field(name: &str) -> bool {
    let name = fold(name);
    let mut words = name.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| FIELDS.contains(&word)) || PROMPTS.iter().any(|it| name.contains(it))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_comes_of_a_click() {
        let question = question_about_click("At", Some("Kedi sunucudan atılır."), None);
        assert_eq!(
            question.unwrap(),
            "Kedi sunucudan atılır. Yapılsın mı? (“At” düğmesi)"
        );
        // The harmless word of the model does not hide the real name.
        let question = question_about_click("mavi düğme", None, Some("Hesabı sil"));
        assert_eq!(question.unwrap(), "“Hesabı sil” tıklansın mı?");
        assert!(question_about_click("kırmızı düğme", Some("Kedi atılır"), None).is_some());
        assert!(question_about_click("Ayarlar", Some("ayarları açar"), None).is_none());
    }

    #[test]
    fn writing_a_message_is_not_sending_it() {
        for field in [
            "mesaj gönderme alanı",
            "#music kanalina mesaj gonder",
            "@kedi kullanıcısına mesaj gönder",
            "Message #general",
        ] {
            assert!(question_about_click(field, None, None).is_none(), "{field}");
        }
        assert!(question_about_click("Mesajı gönder", None, None).is_some());
        assert!(question_about_click("mesaj alanı", None, Some("Gönder")).is_some());
    }
}
