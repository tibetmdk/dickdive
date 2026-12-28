//! Closes applications by their names. Left to the cross in the corner, the
//! model went on clicking there and closed what came up from behind as well.

use anyhow::{Context, Result, bail};

use super::aiming::Target;
use super::desk::on_side;
use super::doer::Doer;
use super::matching::{fold, words_of};
use crate::aim::is_same_word;
use crate::browser::Rect;
use crate::live::{Button, Deed, Point, Side, Which};

const QUITTING_KEYS: [&[&str]; 2] = [&["alt", "f4"], &["ctrl", "q"]];
/// The cross of a window is this close to its corner.
const CORNER: f64 = 40.0;

const BY_NAME: &str = "yapılmadı: uygulama kapatmak için tuş ve çarpı kullanma, close_app'e kapatılacak uygulamanın adını ver";

/// How the person asks for something to be closed.
const CLOSE: [&str; 4] = ["kapa", "cik", "sonlandir", "close"];
/// Applications often have an English name and are called by a Turkish one.
const TURKISH: [(&str, &str); 12] = [
    ("brave", "tarayici"),
    ("calculator", "hesa"),
    ("files", "dosya"),
    ("nautilus", "dosya"),
    ("settings", "ayar"),
    ("text editor", "metin"),
    ("text editor", "not defteri"),
    ("calendar", "takvim"),
    ("clocks", "saat"),
    ("weather", "hava"),
    ("system monitor", "sistem izle"),
    ("console", "terminal"),
];
/// Speaks of what is there without its name.
const POINTING: [&str; 13] = [
    "bunu",
    "sunu",
    "bu uygulama",
    "bu pencere",
    "bu program",
    "su uygulama",
    "su pencere",
    "su program",
    "acik uygulama",
    "acik pencere",
    "hepsi",
    "butun",
    "tum",
];

/// Returns why something is not closed like that.
pub fn object(deed: &Deed) -> Option<&'static str> {
    let quits = |keys: &Vec<String>| QUITTING_KEYS.iter().any(|it| keys == it);
    matches!(deed, Deed::Press { keys, .. } if quits(keys)).then_some(BY_NAME)
}

/// Whether the person wants this very application closed.
pub fn wants_closed(name: &str, request: &str) -> bool {
    let (name, request) = (fold(name), fold(request));
    let words = words_of(&request);
    let is_named = words_of(&name)
        .iter()
        .filter(|word| word.chars().count() > 2)
        .any(|word| words.iter().any(|it| is_same_word(word, it)))
        || TURKISH
            .iter()
            .any(|(english, turkish)| name.contains(english) && request.contains(turkish));
    let is_pointed_at = POINTING.iter().any(|it| request.contains(it));
    CLOSE.iter().any(|it| request.contains(it)) && (is_named || is_pointed_at)
}

impl Doer {
    pub(super) async fn close_app(&self, name: &str, which: Which) -> Result<String> {
        let screens = self.hand.screens().await?;
        let side = match which {
            Which::All | Which::Front => None,
            Which::Main => Some(Side::Main),
            Which::Left => Some(Side::Left),
            Which::Right => Some(Side::Right),
        };
        let screen = match side {
            Some(side) => {
                &on_side(side, &screens, "")
                    .context("ekran bulunamadı")?
                    .name
            }
            None => "",
        };
        let all = which != Which::Front;
        let closed = self.hand.close_app(name, screen, all).await?;
        Ok(format!("{closed} kapatıldı"))
    }

    /// Keeps the model from closing whatever window has come to lie there.
    pub(super) async fn spare_corner(&self, deed: &Deed, target: &Target) -> Result<()> {
        let button = match deed {
            Deed::Click { button, .. } => *button,
            _ => return Ok(()),
        };
        let Some(spot) = target.spot().filter(|_| button == Button::Left) else {
            return Ok(());
        };
        let window = self.hand.look_at(spot).await.ok().and_then(|it| it.window);
        if let Some(window) = window
            && !window.opaque
            && !window.dialog
            && is_corner(window.area, spot)
        {
            bail!(
                "{BY_NAME}. Orası şu pencerenin çarpısıydı: {}",
                window.class
            );
        }
        Ok(())
    }
}

fn is_corner(window: Rect, (x, y): Point) -> bool {
    let right = window.x + window.width;
    (right - CORNER..=right).contains(&x) && (window.y..=window.y + CORNER).contains(&y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_only_what_was_named() {
        for (name, request) in [
            ("Visual Studio Code", "Sağ ekrandaki VS Code'u kapat."),
            ("Brave Web Browser", "Brave'i kapatır mısın?"),
            ("Brave", "tarayıcıyı kapat"),
            ("Calculator", "hesap makinesini kapat"),
            ("Shellroom", "bu uygulamayı kapat"),
            ("Shellroom", "Açık uygulamaların hepsini kapat"),
        ] {
            assert!(wants_closed(name, request), "{name}: {request}");
        }
        for (name, request) in [
            ("Shellroom", "Sağ ekrandaki VS Code'u kapat."),
            ("Shellroom", "Brave uygulamasını kapat"),
            ("Shellroom", "Shellroom'u sağ ekrana taşı"),
        ] {
            assert!(!wants_closed(name, request), "{name}: {request}");
        }
    }

    #[test]
    fn knows_the_cross_of_a_window() {
        let window = Rect {
            x: 1920.0,
            y: 29.0,
            width: 1920.0,
            height: 1051.0,
        };
        // Where it really clicked.
        assert!(is_corner(window, (3821.28, 49.64)));
        assert!(!is_corner(window, (3780.0, 49.64)));
        assert!(!is_corner(window, (3815.0, 15.0)));
        assert!(!is_corner(window, (3821.0, 90.0)));
    }

    #[test]
    fn keys_do_not_close_applications() {
        let press = |keys: &[&str]| Deed::Press {
            keys: keys.iter().map(|key| (*key).to_owned()).collect(),
            effect: String::new(),
        };
        assert!(object(&press(&["alt", "f4"])).is_some());
        assert!(object(&press(&["ctrl", "w"])).is_none());
    }
}
