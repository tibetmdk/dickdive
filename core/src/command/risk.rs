//! Decides which clicks need the person's approval first.

use super::matching::fold;

/// Beginnings of Turkish words, which take suffixes: "sil", "silme", "siliniz".
const TURKISH_STEMS: [&str; 11] = [
    "sil", "kaldir", "gonder", "yolla", "odeme", "satin", "siparis", "onayla", "yayinla", "paylas",
    "havale",
];

const WHOLE_WORDS: [&str; 16] = [
    "ode",
    "delete",
    "remove",
    "send",
    "pay",
    "buy",
    "purchase",
    "order",
    "checkout",
    "submit",
    "publish",
    "post",
    "confirm",
    "transfer",
    "unsubscribe",
    "erase",
];

/// Whether clicking something with this name may be hard to undo. Asking once
/// too often is fine; an element without a name is therefore risky as well.
pub fn is_risky(name: &str) -> bool {
    let name = fold(name);
    let mut words = name
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .peekable();
    words.peek().is_none()
        || words.any(|word| {
            WHOLE_WORDS.contains(&word) || TURKISH_STEMS.iter().any(|stem| word.starts_with(stem))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_before_things_that_are_hard_to_undo() {
        for name in [
            "Sil",
            "Hesabı kaldır",
            "GÖNDER",
            "Ödemeyi tamamla",
            "Öde",
            "Satın al",
            "Send",
            "Pay now",
            "",
        ] {
            assert!(is_risky(name), "{name}");
        }
    }

    #[test]
    fn lets_ordinary_clicks_through() {
        for name in [
            "Rastgele madde",
            "E-posta",
            "Giriş yap",
            "Ara",
            "English",
            "Payment methods",
            "Model",
        ] {
            assert!(!is_risky(name), "{name}");
        }
    }
}
