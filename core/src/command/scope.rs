//! Keeps the model to what was asked for. When it cannot do that, it likes to
//! change something else that comes close.

use super::matching::fold;
use crate::live::Deed;
use crate::system::Setting;

/// Words for something that plays and has a volume of its own.
const PLAYING: [&str; 3] = ["youtube", "video", "sekme"];
/// Words for the computer as a whole.
const COMPUTER: [&str; 5] = ["bilgisayar", "sistem", "genel", "ubuntu", "her sey"];

/// Returns why a deed goes beyond the request, when it does.
pub fn overreach(deed: &Deed, request: &str) -> Option<&'static str> {
    let Deed::SetSystem { setting, .. } = deed else {
        return None;
    };
    let request = fold(request);
    let is_about = |words: &[&str]| words.iter().any(|word| request.contains(word));
    (*setting == Setting::Volume && is_about(&PLAYING) && !is_about(&COMPUTER)).then_some(
        "kişi bilgisayarın sesini istemedi, dokunma. Videonun ya da sekmenin sesi için set_media kullan",
    )
}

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
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Button;
    use crate::system::Change;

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

    #[test]
    fn leaves_the_computer_alone_when_a_video_is_meant() {
        let volume = Deed::SetSystem {
            setting: Setting::Volume,
            change: Change::To(0.0),
        };
        assert!(overreach(&volume, "Şu YouTube'un da sesini kapat").is_some());
        assert!(overreach(&volume, "Videonun sesini kıs").is_some());
        assert!(overreach(&volume, "Bilgisayarın sesini aç, YouTube'unkini kapat").is_none());
        assert!(overreach(&volume, "Sesi kıs").is_none());
        let dark = Deed::SetSystem {
            setting: Setting::DarkMode,
            change: Change::Switch(true),
        };
        assert!(overreach(&dark, "video izlerken karanlık olsun").is_none());
    }
}
