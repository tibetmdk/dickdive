//! What people call the signs on buttons.

use crate::command::{fold, words_of};

/// The signs, and the beginnings of the words for them.
const SIGNS: [(&str, &[&str]); 19] = [
    ("+➕", &["arti", "arttir", "artir", "ekle"]),
    ("-−–➖", &["eksi", "azalt"]),
    ("×✕✖❌", &["carpi", "kapat"]),
    ("⋮⋯…", &["nokta", "menu", "secenek"]),
    ("☰≡", &["menu"]),
    ("⚙", &["ayar"]),
    ("🔍🔎", &["ara", "buyutec"]),
    ("♡♥❤🤍", &["kalp", "kalb", "begen"]),
    ("☆★⭐", &["yildiz", "favori"]),
    ("←‹◀⬅", &["geri", "onceki", "sol"]),
    ("→›➡", &["ileri", "sonraki", "sag"]),
    ("▶⏵", &["oynat", "baslat", "ileri"]),
    ("⏸", &["duraklat", "durdur"]),
    ("🗑", &["sil", "cop"]),
    ("🛒", &["sepet"]),
    ("🔔", &["zil", "bildirim"]),
    ("✏✎", &["duzenle", "kalem"]),
    ("👍", &["begen"]),
    ("🔊🔉🔈🔇", &["ses", "hoparlor"]),
];

/// Whether a button with a sign on it is what was meant.
pub fn is_sign_for(name: &str, what: &str) -> bool {
    let what = fold(what);
    let what = words_of(&what);
    // The line in "E-posta" is no minus.
    let is_sign = |part: &&str| !part.contains(char::is_alphabetic);
    let shown: String = name.split_whitespace().filter(is_sign).collect();
    SIGNS.iter().any(|(signs, names)| {
        let is_called = |word: &&str| names.iter().any(|it| word.starts_with(it));
        shown.contains(|sign| signs.contains(sign)) && what.iter().any(is_called)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_what_signs_are_called() {
        for (name, what) in [
            ("+", "artı butonu"),
            ("♡", "Siyah kupa için kalp simgesi"),
            ("⋮", "üç nokta menüsü"),
            ("⚙️", "Ayarlar simgesi"),
            ("🛒0", "Sepet simgesi"),
            ("Beğen ♡", "kalp simgesi"),
        ] {
            assert!(is_sign_for(name, what), "{name}: {what}");
        }
        for (name, what) in [
            ("−", "artı butonu"),
            ("♡", "üç nokta"),
            ("Kalp", "kalp"),
            ("E-posta", "eksi"),
            ("", "artı"),
        ] {
            assert!(!is_sign_for(name, what), "{name}: {what}");
        }
    }
}
