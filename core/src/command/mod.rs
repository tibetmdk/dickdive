//! Understands typed commands and carries them out.

mod act;
mod approval;
mod converse;
mod matching;
mod parse;
mod risk;
mod run;
mod task;

pub use run::Commander;
