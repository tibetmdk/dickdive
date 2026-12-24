//! What the model gets to see and hear while the person works with it.

mod closeup;
mod microphone;
mod screen;

pub use closeup::enlarge;
pub use microphone::{Microphone, loudness};
pub use screen::{Picture, Screen, Settling};
