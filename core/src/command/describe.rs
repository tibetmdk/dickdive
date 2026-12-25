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
        Deed::Type { text } => format!("Yazıyorum: {text}"),
        Deed::Press { keys, .. } => format!("Basıyorum: {}", keys.join("+")),
        Deed::OpenApp { name } => format!("{name} açılıyor"),
        Deed::OpenAddress { address } => format!("Açıyorum: {address}"),
        Deed::OtherScreen => "Öteki ekrana bakıyorum".to_owned(),
        Deed::Draw { note, .. } => note.clone(),
        Deed::Aim { .. } | Deed::Wait { .. } | Deed::Finish { .. } => "Bekliyorum…".to_owned(),
    }
}

/// What is on the page is told as such: it is not a wish of the person.
pub fn passages(words: &str, found: &FoundWords) -> String {
    if found.found.is_empty() {
        return format!("“{words}” bu sayfada geçmiyor");
    }
    let passages: Vec<String> = found.found.iter().map(|it| format!("“{it}”")).collect();
    let start = match found.complete {
        true => "bulundu, ekrana getirildi. Sayfada yazan",
        false => "tam olarak geçmiyor, en yakını ekrana getirildi. Sayfada yazan",
    };
    format!("{start}: {}", passages.join(" | "))
}

pub fn state_of(media: &Media) -> String {
    let playing = if media.paused { "duruyor" } else { "çalıyor" };
    let sound = match media.muted {
        true => "sessiz".to_owned(),
        false => format!("sesi %{:.0}", media.percent),
    };
    format!("“{}” {playing}, {sound}", media.title)
}
