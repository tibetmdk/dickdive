//! Talks to the GNOME Shell extension that draws the bubble and the cursor.

mod bubble;
mod geometry;
mod hand;
mod input;
mod overlay;
mod proxy;

pub use bubble::Bubble;
pub use hand::{FrontWindow, Hand, WorkScreen};
pub use input::Input;
pub use overlay::{BROWSER_CLASS, Overlay};
