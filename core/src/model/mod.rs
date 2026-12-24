//! The language model. The rest of the program sees only what is exported here,
//! so another provider can be swapped in without touching anything else.

mod gemini;
mod prompt;

pub use gemini::Gemini as Model;
pub use prompt::{Exchange, Prompt, Situation, listed};

/// How long the model may think before it answers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effort {
    /// Answers right away. Enough for most requests.
    Quick,
    /// Thinks first. For long tasks and for recovering from a mistake.
    Careful,
}

/// One piece of the model's answer, in the order it said so.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Say(String),
    Act {
        action: Action,
        /// The request is complete once this is done.
        last: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Click {
        reference: u64,
    },
    Highlight {
        reference: u64,
        note: String,
    },
    Type {
        reference: u64,
        text: String,
        submit: bool,
    },
    Open {
        address: String,
    },
    Scroll {
        down: bool,
    },
    Back,
    /// Gives a page that is still loading more time.
    Wait,
}

impl Action {
    /// The element the action is about, if any.
    pub fn target(&self) -> Option<u64> {
        match self {
            Self::Click { reference }
            | Self::Highlight { reference, .. }
            | Self::Type { reference, .. } => Some(*reference),
            Self::Open { .. } | Self::Scroll { .. } | Self::Back | Self::Wait => None,
        }
    }

    /// Whether the page is sure to look different afterwards, so that whatever
    /// the model planned next was based on something no longer there.
    pub fn changes_page(&self) -> bool {
        match self {
            Self::Type { submit, .. } => *submit,
            Self::Open { .. } | Self::Scroll { .. } | Self::Back | Self::Wait => true,
            Self::Click { .. } | Self::Highlight { .. } => false,
        }
    }
}
