//! Talks to the Brave extension.

mod framing;
pub mod host;
mod link;
mod protocol;

pub use link::BrowserLink;
pub use protocol::{Element, Layout, Rect, Snapshot, Stale};
