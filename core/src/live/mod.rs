//! A model that watches the screen and listens while the person works with it.

mod deed;
mod drawing;
mod link;
mod reading;
mod tools;
mod wire;
mod writing;

pub use deed::{Button, Deed, Part, Point, Side, Which};
pub use link::{Link, MODEL};
pub use wire::{Call, Event};
