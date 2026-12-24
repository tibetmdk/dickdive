//! Talks to the GNOME Shell extension that draws the bubble and the cursor.

mod bubble;
mod geometry;
mod input;
mod overlay;
mod proxy;

pub use bubble::Bubble;
pub use input::Input;
pub use overlay::Overlay;
