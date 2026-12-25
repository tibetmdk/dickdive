//! Compares names the way people do.

use super::signs::is_sign_for;
use crate::command::fold;

/// Names at least this much alike mean the same thing.
pub const ALIKE: f64 = 0.5;

/// For a sign that people have a word for.
const SIGN: f64 = 0.9;

/// Words that say what kind of thing it is rather than what it is called.
const KINDS: [&str; 18] = [
    "dugme", "buton", "simge", "ikon", "sekme", "link", "baglanti", "menu", "kutu", "alan",
    "button", "icon", "tab", "secenek", "acilir", "dropdown", "input", "field",
];

/// How much the model's word for something is like its real name, from 0 to 1.
pub fn likeness(what: &str, name: &str) -> f64 {
    let (what, name) = (fold(what.trim()), fold(name.trim()));
    if name.is_empty() || what.is_empty() {
        return 0.0;
    }
    if what == name {
        return 1.0;
    }
    if is_sign_for(&name, &what) {
        return SIGN;
    }
    let (what, name) = (words(&what), words(&name));
    if what.is_empty() || name.is_empty() {
        return 0.0;
    }
    let shared = what
        .iter()
        .filter(|word| name.iter().any(|other| is_same_word(word, other)))
        .count();
    // Not quite equal, so an equal name goes first.
    0.95 * 2.0 * shared as f64 / (what.len() + name.len()) as f64
}

/// Whether a word only says what kind of thing something is.
pub fn is_kind(word: &str) -> bool {
    // "Listeye ekle" is a name.
    word == "listesi" || KINDS.iter().any(|kind| word.starts_with(kind))
}

fn words(text: &str) -> Vec<&str> {
    let all: Vec<&str> = text
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let telling: Vec<&str> = all.iter().copied().filter(|word| !is_kind(word)).collect();
    if telling.is_empty() { all } else { telling }
}

/// Turkish words take endings: "ayar", "ayarlar", "ayarları".
pub fn is_same_word(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    short == long || short.chars().count() >= 4 && long.starts_with(short)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_names_like_a_person() {
        assert_eq!(likeness("Kaydet", "KAYDET"), 1.0);
        assert!(likeness("ayarlar simgesi", "Ayar") >= ALIKE);
        assert!(likeness("Giriş yap düğmesi", "Giriş yap") > 0.9);
        assert!(likeness("sil", "Silent mode") < ALIKE);
        assert!(likeness("Listeye ekle", "Sepete ekle") < ALIKE);
        assert!(likeness("Konu açılır listesi", "Konu") > 0.9);
        assert_eq!(likeness("ok", ""), 0.0);
    }
}
