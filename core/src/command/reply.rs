//! What a request leads to.

use std::fmt;

use crate::shell::Bubble;

#[derive(Debug, Clone, PartialEq)]
pub enum Reply {
    Answer(String),
    /// It was done. What exactly is only told where the orb cannot be seen.
    Done(String),
    /// Goes on once the person says yes.
    Question(String),
}

impl Reply {
    pub fn into_bubble(self) -> Bubble {
        match self {
            Self::Answer(text) => Bubble::Answer(text),
            Self::Done(_) => Bubble::Done,
            Self::Question(text) => Bubble::Question(text),
        }
    }
}

impl From<String> for Reply {
    fn from(text: String) -> Self {
        Self::Answer(text)
    }
}

/// For the command line, which has no buttons.
impl fmt::Display for Reply {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Answer(text) | Self::Done(text) => formatter.write_str(text),
            Self::Question(text) => write!(formatter, "{text} “evet” ya da “hayır” yaz."),
        }
    }
}
