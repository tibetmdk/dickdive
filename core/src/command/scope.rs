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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::Change;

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
