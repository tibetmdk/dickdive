//! The language model. The rest of the program sees only what is exported here,
//! so another provider can be swapped in without touching anything else.

mod gemini;
mod prompt;

pub use gemini::Gemini as Model;
pub use prompt::Prompt;

/// One thing the model wants to happen, in the order it said so.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Say(String),
    Click { reference: u64 },
    Highlight { reference: u64, note: String },
}
