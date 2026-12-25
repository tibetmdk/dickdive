//! How often a request wants something done.

use super::matching::fold;

/// Words of requests that want something done over and over.
const REPEATING: [&str; 10] = [
    "kez", "kere", "defa", "kadar", "hepsi", "tum", "butun", "surekli", "her", "tekrar",
];

/// Words of requests that are about scrolling and nothing else.
const SCROLLING: [&str; 18] = [
    "asagi",
    "asagiya",
    "yukari",
    "yukariya",
    "saga",
    "sola",
    "kaydir",
    "kaydirsana",
    "biraz",
    "daha",
    "in",
    "cik",
    "sayfayi",
    "sayfa",
    "burada",
    "tamam",
    "azicik",
    "simdi",
];

/// How often a request says to scroll, or nothing when it is about more.
pub fn scrolls_wanted(request: &str) -> Option<usize> {
    let request = fold(request);
    let words: Vec<&str> = request
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let times = |wanted: &str| words.iter().filter(|word| word.starts_with(wanted)).count();
    words
        .iter()
        .all(|word| SCROLLING.contains(word))
        .then(|| times("kaydir").max(times("daha")).max(1))
}

/// Whether doing the same thing again and again is what was asked for.
pub fn wants_repetition(request: &str) -> bool {
    let request = fold(request);
    let mut words = request.split(|letter: char| !letter.is_alphanumeric());
    request.contains(|letter: char| letter.is_ascii_digit())
        || words.any(|word| REPEATING.contains(&word))
}
