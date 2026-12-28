//! What the bubble can show.

/// More than this does not fit on the screen.
const MAX_LETTERS: usize = 700;
/// Of what the person said, the newest words are the ones to check.
const MAX_ASKED: usize = 240;

#[derive(Debug, Clone, PartialEq)]
pub enum Bubble {
    /// What the assistant has to say. Goes away after a while.
    Answer(String),
    /// What it is doing. Stays until something else is shown.
    Working(String),
    /// Something to be answered with yes or no.
    Question(String),
    /// Something was done, and there is nothing to say about it.
    Done,
    /// The same, and it goes on listening.
    Ready,
    /// Nothing is going on, and it waits for the person.
    Rest,
    /// It hears the person. What it said last stays until they go on.
    Listening { said: String },
}

/// Everything in the bubble. The words of the person have a place of their own,
/// so they are never taken for those of the assistant.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Shown {
    pub asked: String,
    pub bubble: Bubble,
}

impl Shown {
    /// The journal keeps what the assistant says, but not `asked`: that may be
    /// something that is dictated.
    pub fn turn_to(&mut self, bubble: Bubble) {
        if self.bubble != bubble {
            tracing::debug!(?bubble, "the bubble says");
        }
        self.bubble = bubble;
    }
}

impl Default for Bubble {
    fn default() -> Self {
        Self::Working(String::new())
    }
}

impl Bubble {
    /// The way the shell extension wants to hear it: kind and text.
    pub fn into_parts(self) -> (&'static str, String) {
        match self {
            Self::Answer(text) => ("answer", shorten(text)),
            Self::Working(text) => ("working", shorten(text)),
            Self::Question(text) => ("question", shorten(text)),
            Self::Done => ("done", String::new()),
            Self::Ready => ("ready", String::new()),
            Self::Rest => ("rest", String::new()),
            Self::Listening { said } => ("listening", shorten(said)),
        }
    }
}

/// Keeps the end of a long request.
pub(super) fn newest(asked: &str) -> String {
    let asked = asked.trim();
    match asked.char_indices().rev().nth(MAX_ASKED - 1) {
        Some((start, _)) if start > 0 => format!("…{}", &asked[start..]),
        _ => asked.to_owned(),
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
        let (_, text) = Bubble::Answer("ş".repeat(800)).into_parts();
        assert_eq!(text.chars().count(), MAX_LETTERS + 1);
        assert!(text.ends_with('…'));
    }

    #[test]
    fn keeps_the_newest_words_of_a_long_request() {
        assert_eq!(newest(" müziği aç "), "müziği aç");
        let long = newest(&format!("{} son", "ş".repeat(400)));
        assert_eq!(long.chars().count(), MAX_ASKED + 1);
        assert!(long.starts_with('…') && long.ends_with(" son"));
    }
}
