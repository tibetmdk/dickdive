//! What the bubble can show.

/// More than this does not fit on the screen.
const MAX_LETTERS: usize = 700;

#[derive(Debug, Clone, PartialEq)]
pub enum Bubble {
    /// What the assistant has to say. Goes away after a while.
    Answer(String),
    /// What it is doing. Stays until something else is shown.
    Working(String),
    /// Something to be answered with yes or no.
    Question(String),
    /// The words heard so far, and how loud it is from 0 to 1.
    Listening { words: String, level: f64 },
}

impl Default for Bubble {
    fn default() -> Self {
        Self::Working(String::new())
    }
}

impl Bubble {
    /// The way the shell extension wants to hear it: kind, text and level.
    pub fn into_parts(self) -> (&'static str, String, f64) {
        match self {
            Self::Answer(text) => ("answer", shorten(text), 0.0),
            Self::Working(text) => ("working", shorten(text), 0.0),
            Self::Question(text) => ("question", shorten(text), 0.0),
            Self::Listening { words, level } => ("listening", shorten(words), level),
        }
    }
}

fn shorten(text: String) -> String {
    match text.char_indices().nth(MAX_LETTERS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_long_texts_between_letters() {
        let (_, text, _) = Bubble::Answer("ş".repeat(800)).into_parts();
        assert_eq!(text.chars().count(), MAX_LETTERS + 1);
        assert!(text.ends_with('…'));
    }
}
