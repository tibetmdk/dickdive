//! Notices when something is about to be closed, left or saved that nobody wanted
//! closed, left or saved.

use super::closing::wants_closed;
use super::matching::fold;
use crate::live::Deed;

/// Combinations that close a tab, a window or a whole program.
const CLOSING_KEYS: [&str; 5] = ["ctrl+w", "ctrl+f4", "ctrl+shift+w", "alt+f4", "ctrl+q"];
/// What the person may call the things that are closed.
const CLOSABLE: [&str; 9] = [
    "sekme", "pencere", "brave", "tarayici", "uygulama", "program", "bunu", "sunu", "hepsi",
];

/// Leaving something others are in, like a call.
const LEAVING: [&str; 5] = ["baglantiyi kes", "ayril", "disconnect", "leave", "hang up"];
/// How the person may ask for that.
const WANTS_TO_LEAVE: [&str; 8] = [
    "kes",
    "ayril",
    "cik",
    "kapat",
    "disconnect",
    "leave",
    "birak",
    "get out",
];

/// Buttons that make changes last.
const SAVING: [&str; 4] = ["kaydet", "uygula", "save", "apply"];

/// Returns the question to ask before a tab or window is closed that nobody
/// wanted closed, or something is saved that nobody wanted saved.
/// `found` is what something is really called, when that is known.
pub fn unasked(deed: &Deed, found: Option<&str>, request: &str) -> Option<String> {
    let request = fold(request);
    let wants_closing = request.contains("kapa");
    let names_it = CLOSABLE.iter().any(|word| request.contains(word));
    match deed {
        Deed::Click { what, .. } => {
            let name = fold(what);
            let real_name = fold(found.unwrap_or_default());
            let is_saving = |text: &str| {
                let mut words = text.split(|letter: char| !letter.is_alphanumeric());
                words.any(|word| SAVING.contains(&word))
            };
            if (is_saving(&name) || is_saving(&real_name)) && !is_saving(&request) {
                return Some(format!("Kaydedilsin mi? ({what})"));
            }
            let leaves = |text: &str| LEAVING.iter().any(|it| text.contains(it));
            if (leaves(&name) || leaves(&real_name))
                && !WANTS_TO_LEAVE.iter().any(|it| request.contains(it))
            {
                return Some(format!("Bağlantıdan çıkılsın mı? ({what})"));
            }
            let closes = ["kapa", "carpi", "close"]
                .iter()
                .any(|it| name.contains(it));
            (closes && name.contains("sekme") && !(wants_closing && names_it))
                .then(|| format!("Sekme kapatılsın mı? ({what})"))
        }
        Deed::Press { keys, effect } => {
            let keys = keys.join("+");
            (CLOSING_KEYS.contains(&keys.as_str()) && !wants_closing)
                .then(|| format!("{keys} ile kapatılsın mı? ({effect})"))
        }
        Deed::CloseApp { name, .. } => {
            (!wants_closed(name, &request)).then(|| format!("{name} kapatılsın mı?"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Button;

    #[test]
    fn asks_before_closing_what_nobody_wanted_closed() {
        let click = |what: &str| Deed::Click {
            at: (0.1, 0.1),
            what: what.to_owned(),
            button: Button::Left,
            times: 1,
            small: true,
            effect: None,
        };
        let cross = click("Video sekmesinin kapatma çarpısı");
        assert!(unasked(&cross, None, "Tamam, tekrar videoya gel").is_some());
        assert!(unasked(&cross, None, "YouTube'un sesini kapat").is_some());
        assert!(unasked(&cross, None, "Şu sekmeyi kapat").is_none());
        assert!(unasked(&click("YouTube sekmesi"), None, "YouTube'a geç").is_none());
        assert!(
            unasked(
                &click("çeviri önerisini kapatma çarpısı"),
                None,
                "öneriyi kapat"
            )
            .is_none()
        );
        assert!(unasked(&click("Kaydet"), None, "Beni sarılaştır").is_some());
        assert!(unasked(&click("mavi düğme"), Some("Save"), "Beni sarılaştır").is_some());
        assert!(unasked(&click("Kaydet"), None, "Rengi sarı yap ve kaydet").is_none());
        let leave = click("Bağlantıyı Kes");
        assert!(unasked(&leave, None, "Kedi botunu kanaldan atsana").is_some());
        assert!(unasked(&leave, None, "Ses kanalından çık").is_none());
        let keys = Deed::Press {
            keys: vec!["ctrl".into(), "w".into()],
            effect: "sekmeyi kapatır".into(),
        };
        assert!(unasked(&keys, None, "videoya dön").is_some());
        assert!(unasked(&keys, None, "sekmeyi kapat").is_none());
    }
}
