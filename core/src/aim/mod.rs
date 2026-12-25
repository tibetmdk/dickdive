//! Finds out where exactly something is. The model only guesses places from a
//! picture, but most of what is on the screen knows its own.

mod a11y;
mod apps;
mod choose;
mod finder;
mod likeness;
mod rows;
mod signs;

pub use finder::{Finder, Found, Slider};
pub use likeness::{is_kind, is_same_word};
