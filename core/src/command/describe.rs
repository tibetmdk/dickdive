//! Puts into words what is being done, and how things are afterwards.

use crate::browser::{FoundWords, Media};
use crate::live::Deed;

/// What the bubble says while it happens.
pub fn describe(deed: &Deed) -> String {
    match deed {
        Deed::Click { what, .. } => format!("Tıklıyorum: {what}"),
        Deed::SetSlider { what, value, .. } => format!("{what}: %{:.0}", value * 100.0),
        Deed::SetSystem { setting, .. } => format!("{} ayarlanıyor", setting.name()),
        Deed::SetMedia { .. } => "Videoyu ayarlıyorum".to_owned(),
        Deed::Drag { what, .. } => format!("Sürüklüyorum: {what}"),
        Deed::Scroll { down: true, .. } => "Aşağı kaydırıyorum".to_owned(),
        Deed::Scroll { .. } => "Yukarı kaydırıyorum".to_owned(),
        Deed::FindWords { words } => format!("Sayfada arıyorum: {words}"),
        Deed::Fill { fields } => {
            let names: Vec<&str> = fields.iter().map(|(what, _)| what.as_str()).collect();
            format!("Dolduruyorum: {}", names.join(", "))
        }
        Deed::Type { text, .. } => format!("Yazıyorum: {text}"),
        Deed::Press { keys, .. } => format!("Basıyorum: {}", keys.join("+")),
        Deed::OpenApp { name } => format!("{name} açılıyor"),
        Deed::MoveApp { name, .. } => format!("{name} taşınıyor"),
        Deed::CloseApp { name, .. } => format!("{name} kapatılıyor"),
        Deed::OpenAddress { address } => format!("Açıyorum: {address}"),
        Deed::OtherScreen { .. } => "Öteki ekrana bakıyorum".to_owned(),
        Deed::Frame { note, .. } => note.clone(),
        Deed::Sketch { what, .. } => format!("Çiziyorum: {what}"),
        Deed::Aim { .. } | Deed::Wait { .. } | Deed::Finish { .. } => "Bekliyorum…".to_owned(),
    }
}

/// What is on the page is told as such: it is not a wish of the person.
/// `place` is where the first one is, in thousandths of the screen.
pub fn passages(words: &str, found: &FoundWords, place: Option<(f64, f64)>) -> String {
    if found.found.is_empty() {
        let buttons = match found.buttons.is_empty() {
            true => String::new(),
            false => format!(
                "Sayfadaki düğme ve alanlar: {}. Aradığın bunlardan biriyse adını find_on_page ile ara. ",
                found.buttons.join(", ")
            ),
        };
        return format!(
            "“{words}” bu sayfada yazmıyor. {buttons}Bir ürün ya da bilgiyse burada yoktur, finish ile söyle. Bir form ya da bölümse başlığı farklı olabilir"
        );
    }
    let passages: Vec<String> = found.found.iter().map(|it| format!("“{it}”")).collect();
    let start = match found.complete {
        true => format!("“{words}” bulundu"),
        false => format!("“{words}” tam olarak geçmiyor, en yakını bulundu"),
    };
    let place = place.map_or(String::new(), |(x, y)| format!(" (x {x:.0}, y {y:.0})"));
    format!(
        "{start}, ekrana getirildi{place}. Sayfada yazan: {}",
        passages.join(" | ")
    )
}

pub fn state_of(media: &Media) -> String {
    let playing = if media.paused { "duruyor" } else { "çalıyor" };
    let sound = match media.muted {
        true => "sessiz".to_owned(),
        false => format!("sesi %{:.0}", media.percent),
    };
    format!("“{}” {playing}, {sound}", media.title)
}
