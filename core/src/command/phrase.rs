//! Evens out how things are typed and said, so that they can be compared.

use std::ops::Range;

use super::matching::fold;

/// Words that change nothing about what is asked.
const FILLERS: [&str; 15] = [
    "lutfen", "hadi", "haydi", "bana", "bir", "bi", "su", "sunu", "bunu", "kanka", "ya", "simdi",
    "artik", "hemen", "ve",
];

/// A request word by word, as written and in a plain form for comparing.
pub struct Phrase<'a> {
    originals: Vec<&'a str>,
    plain: Vec<String>,
}

impl<'a> Phrase<'a> {
    /// Folds letters and leaves out punctuation and fillers: "Lütfen şarkıyı
    /// durdur!" becomes "sarkiyi durdur".
    pub fn new(request: &'a str) -> Self {
        let (originals, plain) = request
            .split_whitespace()
            .map(|word| word.trim_matches(is_punctuation))
            // Phones and speech recognition write the curly kind.
            .map(|word| (word, fold(&word.replace('’', "'"))))
            .filter(|(_, plain)| !plain.is_empty() && !FILLERS.contains(&plain.as_str()))
            .unzip();
        Self { originals, plain }
    }

    pub fn words(&self) -> Vec<&str> {
        self.plain.iter().map(String::as_str).collect()
    }

    /// Some of the words the way they were written.
    pub fn as_written(&self, range: Range<usize>) -> String {
        self.originals[range].join(" ")
    }
}

/// Drops what speech recognition puts after a sentence.
pub fn without_full_stop(text: &str) -> &str {
    text.trim().trim_end_matches(is_punctuation).trim_end()
}

fn is_punctuation(letter: char) -> bool {
    matches!(
        letter,
        '.' | ',' | '!' | '?' | '…' | ':' | ';' | '"' | '“' | '”'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evens_out_wording() {
        let words = |request: &str| Phrase::new(request).words().join(" ");
        assert_eq!(words("Lütfen şarkıyı durdur!"), "sarkiyi durdur");
        assert_eq!(words("YouTube’u  aç."), "youtube'u ac");
        assert_eq!(without_full_stop(" Evet. "), "Evet");
    }

    #[test]
    fn gives_words_back_as_written() {
        let phrase = Phrase::new("Bana Barış Manço çal.");
        assert_eq!(phrase.words(), ["baris", "manco", "cal"]);
        assert_eq!(phrase.as_written(0..2), "Barış Manço");
    }
}
