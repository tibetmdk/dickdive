//! Understands typed commands and carries them out.

mod act;
mod approval;
mod converse;
mod eyes;
mod habits;
mod learn;
mod listen;
mod lookup;
mod matching;
mod parse;
mod phrase;
mod reflex;
mod reply;
mod risk;
mod run;
mod sites;
mod task;

pub use habits::Habits;
pub use listen::Purpose;
pub use run::Commander;
