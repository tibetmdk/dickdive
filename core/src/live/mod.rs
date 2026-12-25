//! A model that watches the screen and listens while the person works with it.

mod deed;
mod link;
mod reading;
mod tools;
mod wire;
mod writing;

pub use deed::{Button, Deed, Point};
pub use link::Link;
pub use wire::{Call, Event};
