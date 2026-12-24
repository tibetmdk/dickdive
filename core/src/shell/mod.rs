//! Talks to the GNOME Shell extension that draws the bubble and the cursor.

mod geometry;
mod input;
mod overlay;
mod proxy;

pub use input::Input;
pub use overlay::Overlay;
