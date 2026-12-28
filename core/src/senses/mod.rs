//! What the model gets to see and hear while the person works with it.

mod closeup;
mod cover;
mod difference;
mod microphone;
mod motion;
mod screen;
mod settling;
mod squares;
mod still;

pub use closeup::{enlarge, is_same, shrink};
pub use cover::{frame, paint_over, paste};
pub use difference::{Difference, Ignored, compare, has_changed_at};
pub use microphone::{Microphone, loudness};
use motion::Motion;
pub use screen::{Picture, Screen, View, size_of};
use settling::Settling;
pub use settling::{Effect, Settled};
