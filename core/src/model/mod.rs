//! The language model. The rest of the program sees only what is exported here,
//! so another provider can be swapped in without touching anything else.

mod call;
mod codex;
mod gemini;
mod prompt;
mod provider;
mod router;
mod tools;

use crate::browser::Place;

pub use prompt::{Exchange, Prompt, Situation, is_blank, listed};
pub use router::Model;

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
    /// Asks for a picture of the page.
    Look,
    /// Clicks on something seen in the picture.
    ClickAt {
        place: Place,
        what: String,
    },
}

impl Action {
    /// The element the action is about, if any.
    pub fn target(&self) -> Option<u64> {
        match self {
            Self::Click { reference }
            | Self::Highlight { reference, .. }
            | Self::Type { reference, .. } => Some(*reference),
            Self::Open { .. }
            | Self::Scroll { .. }
            | Self::Back
            | Self::Wait
            | Self::Look
            | Self::ClickAt { .. } => None,
        }
    }

    /// Whether the page is sure to look different afterwards, so that whatever
    /// the model planned next was based on something no longer there.
    pub fn changes_page(&self) -> bool {
        match self {
            Self::Type { submit, .. } => *submit,
            Self::Open { .. } | Self::Scroll { .. } | Self::Back | Self::Wait | Self::Look => true,
            Self::Click { .. } | Self::ClickAt { .. } | Self::Highlight { .. } => false,
        }
    }
}
