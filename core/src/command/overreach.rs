//! Keeps the model to the settings that were asked for. When it cannot do what
//! was wanted, it likes to change something else that comes close.

use super::matching::fold;
use crate::live::Deed;
use crate::system::Setting;

/// Words for something that plays and has a volume of its own.
const PLAYING: [&str; 3] = ["youtube", "video", "sekme"];
/// Words for the computer as a whole.
const COMPUTER: [&str; 5] = ["bilgisayar", "sistem", "genel", "ubuntu", "her sey"];

/// A request this short may only make sense after the one before: "biraz daha".
const FOLLOW_UP: usize = 3;

const NOT_THE_VOLUME: &str = "kişi bilgisayarın sesini istemedi, dokunma. Videonun ya da sekmenin sesi için set_media kullan";

/// How people speak about a setting: beginnings of words, or whole phrases.
fn words_for(setting: Setting) -> &'static [&'static str] {
    match setting {
        Setting::Volume => &[
            "ses", "sustur", "hoparlor", "volume", "mute", "duyul", "duyam", "gurultu", "kis ",
            "kissana", "kisar",
        ],
        Setting::Microphone => &["mikrofon", "mic", "mute", "sustur", "sesim", "beni duy"],
        Setting::DarkMode => &[
            "karanlik",
            "koyu",
            "dark",
            "aydinlik",
            "tema",
            "acik mod",
            "acik renk",
            "gece modu",
            "siyah",
            "beyaz",
        ],
        Setting::NightLight => &["gece", "isik", "isig", "sari", "goz", "night"],
        Setting::DoNotDisturb => &["bildirim", "rahatsiz", "sessiz", "odak", "disturb", "uyari"],
    }
}

/// Returns why a deed goes beyond the request, when it does. `earlier` is what
/// was asked for before.
pub fn overreach(deed: &Deed, request: &str, earlier: Option<&str>) -> Option<String> {
    let Deed::SetSystem { setting, .. } = deed else {
        return None;
    };
    let now = plain(request);
    if *setting == Setting::Volume && has_any(&now, &PLAYING) && !has_any(&now, &COMPUTER) {
        return Some(NOT_THE_VOLUME.to_owned());
    }
    let words = words_for(*setting);
    let is_follow_up = now.split_whitespace().count() <= FOLLOW_UP;
    let was_meant = is_follow_up && earlier.is_some_and(|it| has_any(&plain(it), words));
    (!has_any(&now, words) && !was_meant).then(|| {
        format!(
            "kişi “{}” ayarını istemedi, dokunma. İstenen yapılamıyorsa yerine başka bir şeyi değiştirme, yapamadığını finish ile söyle",
            setting.name()
        )
    })
}

/// Only words, with a space around each.
fn plain(text: &str) -> String {
    let folded = fold(text);
    let words = folded.split(|letter: char| !letter.is_alphanumeric());
    let words: Vec<&str> = words.filter(|word| !word.is_empty()).collect();
    format!(" {} ", words.join(" "))
}

/// Whether one of these is at the beginning of a word.
fn has_any(text: &str, beginnings: &[&str]) -> bool {
    let mut beginnings = beginnings.iter();
    beginnings.any(|it| text.contains(&format!(" {it}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Change;

    fn refuses(setting: Setting, request: &str, earlier: Option<&str>) -> bool {
        let change = Change::Switch(true);
        overreach(&Deed::SetSystem { setting, change }, request, earlier).is_some()
    }

    #[test]
    fn leaves_the_computer_alone_when_a_video_is_meant() {
        for request in ["Şu YouTube'un da sesini kapat", "Videonun sesini kıs"] {
            assert!(refuses(Setting::Volume, request, None), "{request}");
        }
        for request in [
            "Bilgisayarın sesini aç, YouTube'unkini kapat",
            "Sesi kıs",
            "Biraz kıs",
        ] {
            assert!(!refuses(Setting::Volume, request, None), "{request}");
        }
    }

    #[test]
    fn changes_only_the_setting_that_was_named() {
        // As it really happened: it could not do that, and changed other things.
        let request = "Ayarlardan parlaklığı 80 yap ve kaydet";
        for setting in [
            Setting::Volume,
            Setting::Microphone,
            Setting::DarkMode,
            Setting::NightLight,
            Setting::DoNotDisturb,
        ] {
            assert!(refuses(setting, request, None), "{setting:?}");
        }
        assert!(!refuses(
            Setting::DarkMode,
            "video izlerken karanlık olsun",
            None
        ));
        assert!(!refuses(Setting::DarkMode, "Karanlık modu aç", None));
        assert!(!refuses(Setting::NightLight, "Gece ışığını kapat", None));
        assert!(!refuses(Setting::DoNotDisturb, "Bildirimleri sustur", None));
        assert!(!refuses(Setting::Microphone, "Mikrofonumu kapat", None));
        // "kişi" is not "kıs".
        assert!(refuses(Setting::Volume, "Şu kişiye yaz", None));
    }

    #[test]
    fn understands_what_goes_on_from_the_request_before() {
        let before = Some("Bilgisayarın sesini kapat");
        assert!(!refuses(Setting::Volume, "Geri aç.", before));
        assert!(!refuses(Setting::Volume, "Biraz daha.", before));
        assert!(refuses(Setting::Volume, "Geri aç.", Some("Discord'u aç")));
        let long = "Şimdi de bana Ankara'nın nüfusunu söyle";
        assert!(refuses(Setting::Volume, long, before));
    }
}
