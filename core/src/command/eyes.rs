//! Guesses whether a request is about how something looks.

use super::phrase::Phrase;

/// Beginnings of words, because Turkish puts its endings after them.
const VISUAL_STEMS: [&str; 25] = [
    "resim",
    "resmi",
    "resme",
    "gorsel",
    "goruntu",
    "foto",
    "harita",
    "grafi",
    "cizim",
    "logo",
    "simge",
    "renk",
    "reng",
    "kirmizi",
    "mavi",
    "yesil",
    "sari",
    "turuncu",
    "pembe",
    "mor",
    "siyah",
    "beyaz",
    "gri",
    "kahverengi",
    "kapak",
];

/// Taking a picture right away saves the model from asking for it first. A
/// wrong guess costs little: the model can still ask, or ignore the picture.
pub fn needs_eyes(request: &str) -> bool {
    Phrase::new(request)
        .words()
        .iter()
        .any(|word| VISUAL_STEMS.iter().any(|stem| word.starts_with(stem)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_requests_about_looks() {
        for request in [
            "kırmızı daireye tıkla",
            "bu resimde ne yazıyor",
            "Fotoğrafta kim var?",
        ] {
            assert!(needs_eyes(request), "{request}");
        }
        for request in ["ilk sonucu aç", "nüfusu kaç kişi", "arama kutusu nerede"] {
            assert!(!needs_eyes(request), "{request}");
        }
    }
}
