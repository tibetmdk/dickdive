//! Knows how the screens stand on the desk, and which of them is spoken of. In
//! every list the main screen comes first.

use super::matching::{fold, words_of};
use crate::live::Side;
use crate::shell::WorkScreen;

/// What people call a screen by, before the word for it.
const NAMES: [(&str, Named); 20] = [
    ("sol", Named::At("sol")),
    ("soldaki", Named::At("sol")),
    ("solumdaki", Named::At("sol")),
    ("sag", Named::At("sağ")),
    ("sagdaki", Named::At("sağ")),
    ("sagimdaki", Named::At("sağ")),
    ("orta", Named::At("orta")),
    ("ortadaki", Named::At("orta")),
    ("ust", Named::At("üst")),
    ("ustteki", Named::At("üst")),
    ("alt", Named::At("alt")),
    ("alttaki", Named::At("alt")),
    ("ana", Named::Main),
    ("birinci", Named::Main),
    ("oteki", Named::Other),
    ("obur", Named::Other),
    ("diger", Named::Other),
    ("ikinci", Named::Other),
    ("yan", Named::Other),
    ("yandaki", Named::Other),
];
const ALL: [&str; 5] = ["iki", "uc", "her", "butun", "tum"];
/// "Ekran görüntüsü" and the like are no screens.
const NO_SCREEN: [&str; 4] = ["goruntu", "kart", "koruyucu", "klavye"];

#[derive(Clone, Copy)]
enum Named {
    At(&'static str),
    Main,
    Other,
}

#[derive(Debug, PartialEq)]
pub enum Spoken {
    One(WorkScreen),
    All,
}

/// Which screens a request names, such as "sol ekranda". `seen` is the name of
/// the one that is looked at.
pub fn spoken_of(request: &str, screens: &[WorkScreen], seen: &str) -> Option<Spoken> {
    if screens.len() < 2 {
        return None;
    }
    let request = fold(request);
    let words = words_of(&request);
    let mut spoken: Vec<&WorkScreen> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let is_other_thing = words
            .get(at + 1)
            .is_some_and(|next| NO_SCREEN.iter().any(|it| next.starts_with(it)));
        if !is_screen(word) || is_other_thing {
            continue;
        }
        // "Sol taraftaki ekran" is the left one as well.
        let mut before = words[..at].iter().rev();
        let Some(name) = before.find(|word| !word.starts_with("taraf")) else {
            if is_several(word) {
                return Some(Spoken::All);
            }
            continue;
        };
        if is_several(word) || ALL.contains(name) {
            return Some(Spoken::All);
        }
        let named = NAMES.iter().find(|(it, _)| it == name);
        spoken.extend(named.and_then(|(_, named)| find(*named, screens, seen)));
    }
    spoken.dedup_by(|a, b| a.name == b.name);
    match spoken[..] {
        [] => None,
        [one] => Some(Spoken::One(one.clone())),
        _ => Some(Spoken::All),
    }
}

fn is_screen(word: &str) -> bool {
    word.starts_with("ekran") || word.starts_with("monitor")
}

fn is_several(word: &str) -> bool {
    word.starts_with("ekranlar") || word.starts_with("monitorler")
}

fn find<'a>(named: Named, screens: &'a [WorkScreen], seen: &str) -> Option<&'a WorkScreen> {
    match named {
        Named::Main => screens.first(),
        Named::Other => next(screens, seen),
        Named::At(place) => screens.iter().find(|it| place_of(it, screens) == place),
    }
}

/// The one after `seen`, and after the last the first one again.
fn next<'a>(screens: &'a [WorkScreen], seen: &str) -> Option<&'a WorkScreen> {
    let now = screens.iter().position(|it| it.name == seen);
    screens.get(now.map_or(0, |now| (now + 1) % screens.len()))
}

/// The screen the model means.
pub fn on_side<'a>(to: Side, screens: &'a [WorkScreen], seen: &str) -> Option<&'a WorkScreen> {
    let from_the_left = |a: &&WorkScreen, b: &&WorkScreen| a.area.x.total_cmp(&b.area.x);
    match to {
        Side::Other => next(screens, seen),
        Side::Main => screens.first(),
        Side::Left => screens.iter().min_by(from_the_left),
        Side::Right => screens.iter().max_by(from_the_left),
    }
}

/// From left to right, or from top to bottom when they stand on each other.
fn in_order(screens: &[WorkScreen]) -> (Vec<&WorkScreen>, bool) {
    let mut order: Vec<&WorkScreen> = screens.iter().collect();
    order.sort_by(|a, b| a.area.x.total_cmp(&b.area.x));
    let is_row = order
        .windows(2)
        .all(|two| two[0].area.x + two[0].area.width <= two[1].area.x);
    if !is_row {
        order.sort_by(|a, b| a.area.y.total_cmp(&b.area.y));
    }
    (order, is_row)
}

/// "sol", "orta" or "sağ".
fn place_of(screen: &WorkScreen, screens: &[WorkScreen]) -> &'static str {
    let (order, is_row) = in_order(screens);
    let (first, last) = if is_row {
        ("sol", "sağ")
    } else {
        ("üst", "alt")
    };
    match order.iter().position(|it| it.name == screen.name) {
        Some(0) => first,
        Some(at) if at + 1 == order.len() => last,
        _ => "orta",
    }
}

/// Such as "sağ ekran (MSI G27C4X, ana ekran)".
pub fn call(screen: &WorkScreen, screens: &[WorkScreen]) -> String {
    let is_main = screens.first().is_some_and(|it| it.name == screen.name);
    let main = if is_main { ", ana ekran" } else { "" };
    let place = place_of(screen, screens);
    format!("{place} ekran ({}{main})", screen.title)
}

/// Tells the model which screens there are, and which one it sees.
pub fn introduce(screens: &[WorkScreen]) -> Option<String> {
    if screens.len() < 2 {
        return None;
    }
    let (order, is_row) = in_order(screens);
    let direction = if is_row {
        "soldan sağa"
    } else {
        "yukarıdan aşağıya"
    };
    let names: Vec<String> = order.iter().map(|it| call(it, screens)).collect();
    Some(format!(
        "Kişinin {} ekranı var, {direction}: {}. Canlı görüntü ana ekrandan gelir ve istekler onunla ilgilidir; ötekini o an görmezsin ama other_screen ile bakabilirsin. Kişi öteki ekrandan söz ederse program onu kendisi gösterir ve bunu sana söyler. Görmediğin ekranda ne olduğunu tahmin etme. Bir uygulama görüntüde yoksa open_app ile öne getir, öteki ekrandaysa görüntü oraya geçer.",
        screens.len(),
        names.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Rect;

    fn screen(title: &str, x: f64, y: f64) -> WorkScreen {
        let area = Rect {
            x,
            y,
            width: 1920.0,
            height: 1080.0,
        };
        WorkScreen {
            name: title.to_lowercase(),
            title: title.to_owned(),
            area,
            orb: area,
        }
    }

    #[test]
    fn says_which_screens_there_are() {
        let desk = [
            screen("MSI", 1920.0, 0.0),
            screen("ASUS", 3840.0, 0.0),
            screen("LG", 0.0, 0.0),
        ];
        let told = introduce(&desk).unwrap();
        assert!(told.starts_with("Kişinin 3 ekranı var, soldan sağa: sol ekran (LG), orta ekran (MSI, ana ekran), sağ ekran (ASUS)."), "{told}");
        assert!(introduce(&desk[..1]).is_none());
        let tower = [screen("MSI", 0.0, 1080.0), screen("LG", 0.0, 0.0)];
        assert_eq!(call(&tower[1], &tower), "üst ekran (LG)");
    }

    #[test]
    fn knows_which_screen_is_spoken_of() {
        let desk = [screen("MSI", 1920.0, 0.0), screen("LG", 0.0, 0.0)];
        let spoken = |request: &str| spoken_of(request, &desk, "msi");
        let (msi, lg) = (desk[0].clone(), desk[1].clone());
        for request in [
            "Sol ekranda ne var?",
            "sol monitörümdeki videoyu durdur",
            "Soldaki ekranı görüyor musun?",
            "sol taraftaki monitörde ne yazıyor",
            "Öteki ekranda ne açık?",
            "ikinci monitöre bak",
        ] {
            assert_eq!(spoken(request), Some(Spoken::One(lg.clone())), "{request}");
        }
        for request in ["Sağ ekranımda ne var?", "ana ekrana bak"] {
            assert_eq!(spoken(request), Some(Spoken::One(msi.clone())), "{request}");
        }
        for request in [
            "İki ekranımı da görüyor musun?",
            "Ekranlarımda ne var?",
            "her iki monitörde ne açık",
            "sol ekrandakini sağ ekrana al",
        ] {
            assert_eq!(spoken(request), Some(Spoken::All), "{request}");
        }
        for request in [
            "Bu ekranda ne var?",
            "soldaki videoyu aç",
            "ekranın sol tarafına tıkla",
            "tam ekran yap",
            "sol ekran görüntüsünü sil",
            "üst ekrana bak",
        ] {
            assert_eq!(spoken(request), None, "{request}");
        }
        assert_eq!(spoken_of("sol ekranda ne var", &desk[..1], "msi"), None);
        // Seen from the left one, the other is the right one.
        assert_eq!(
            spoken_of("öteki ekran", &desk, "lg"),
            Some(Spoken::One(msi))
        );
    }

    #[test]
    fn finds_the_side_that_is_meant() {
        let desk = [screen("MSI", 1920.0, 0.0), screen("LG", 0.0, 0.0)];
        let find = |to| on_side(to, &desk, "lg").unwrap().title.as_str();
        assert_eq!(find(Side::Main), "MSI");
        assert_eq!(find(Side::Right), "MSI");
        assert_eq!(find(Side::Left), "LG");
        assert_eq!(find(Side::Other), "MSI");
    }
}
