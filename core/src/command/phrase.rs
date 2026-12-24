//! Evens out how things are typed and said, so that they can be compared.

use super::matching::fold;

/// Words that change nothing about what is asked.
const FILLERS: [&str; 14] = [
    "lutfen", "hadi", "haydi", "bana", "bir", "bi", "su", "sunu", "bunu", "kanka", "ya", "simdi",
    "artik", "hemen",
];

/// Folds letters, drops punctuation and fillers: "Lütfen şarkıyı durdur!"
/// becomes "sarkiyi durdur".
pub fn plain(text: &str) -> String {
    // Phones and speech recognition write the curly kind.
    fold(&text.replace('’', "'"))
        .split(|letter: char| !letter.is_alphanumeric() && letter != '\'')
        .filter(|word| !word.is_empty() && !FILLERS.contains(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drops what speech recognition puts after a sentence.
pub fn without_full_stop(text: &str) -> &str {
    text.trim()
        .trim_end_matches(['.', '!', '?', '…'])
        .trim_end()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evens_out_wording() {
        assert_eq!(plain("Lütfen şarkıyı durdur!"), "sarkiyi durdur");
        assert_eq!(plain("YouTube’u  aç."), "youtube'u ac");
        assert_eq!(plain("YouTube'u aç"), "youtube'u ac");
        assert_eq!(without_full_stop(" Evet. "), "Evet");
    }
}
