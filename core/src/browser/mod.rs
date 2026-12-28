//! Talks to the Brave extension.

mod framing;
pub mod host;
mod link;
mod protocol;

pub use link::BrowserLink;
pub use protocol::{
    Element, Focus, FoundWords, Layout, Media, MediaCommand, Named, News, Place, Rect, Screenshot,
    Snapshot, Stale, Target, Track, Whereabouts,
};
