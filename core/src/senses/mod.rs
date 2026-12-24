//! What the model gets to see and hear while the person works with it.

mod microphone;
mod screen;

pub use microphone::{Microphone, loudness};
pub use screen::{Picture, Screen, Settling};
