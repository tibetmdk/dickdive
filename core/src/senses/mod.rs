//! What the model gets to see and hear while the person works with it.

mod closeup;
mod cover;
mod difference;
mod microphone;
mod screen;

pub use closeup::enlarge;
pub use cover::paint_over;
pub use difference::has_changed;
pub use microphone::{Microphone, loudness};
pub use screen::{Picture, Screen, Settling};
