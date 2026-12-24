//! Understands typed commands and carries them out.

mod act;
mod approval;
mod converse;
mod matching;
mod parse;
mod phrase;
mod reflex;
mod risk;
mod run;
mod sites;
mod task;

pub use run::Commander;
