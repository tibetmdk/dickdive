//! Messages exchanged with the Brave extension.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize)]
pub struct Request<'a> {
    pub id: u64,
    pub method: &'a str,
    pub params: Value,
}

#[derive(Deserialize)]
pub struct Response {
    pub id: u64,
    #[serde(default)]
    pub result: Value,
    pub error: Option<String>,
    #[serde(default)]
    pub stale: bool,
}

/// The page has moved on since it was read. Reading it again is all it takes.
#[derive(Debug)]
pub struct Stale(pub String);

impl std::fmt::Display for Stale {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Stale {}

/// A rectangle in CSS pixels, relative to the page's viewport.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Element {
    #[serde(rename = "ref")]
    pub reference: u64,
    pub role: String,
    pub name: String,
    pub rect: Rect,
    #[serde(default)]
    pub disabled: bool,
    /// Whether pressing Enter in this field only searches.
    #[serde(default)]
    pub search: bool,
    /// Whether clicking it only unfolds a menu to choose from.
    #[serde(default)]
    pub opens: bool,
    #[serde(default)]
    pub offscreen: bool,
    /// Only shows while the pointer is over it, like the controls of a video.
    #[serde(default)]
    pub hidden: bool,
}

/// Size and scale of the page area.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Layout {
    pub zoom: f64,
    /// Visible height of the page in screen pixels.
    pub height: f64,
}

/// One loaded document. Its id changes whenever the page is loaded again.
#[derive(Debug, Clone, Deserialize)]
pub struct Page {
    pub id: String,
    pub url: String,
    pub title: String,
}

/// The page in front, or the one that is on its way there.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Whereabouts {
    pub address: String,
    pub title: String,
}

/// Whether there is another page in front than before.
#[derive(Debug, Deserialize)]
pub struct Arrived {
    pub moved: bool,
}

/// A place on the visible page, as fractions of its width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
}

/// What is at a place.
#[derive(Debug, Deserialize)]
pub struct Inspected {
    pub rect: Rect,
    /// Missing when nothing there is known to be operable.
    pub name: Option<String>,
}

/// What the keyboard goes to in the browser.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Focus {
    /// Not when it is the address bar, for example.
    pub on_page: bool,
    #[serde(default)]
    pub search: bool,
    #[serde(default)]
    pub password: bool,
    /// Missing when that is not known.
    pub takes_text: Option<bool>,
    pub layout: Layout,
}

/// Whether a text that should have been sent is still in its field.
#[derive(Debug, Deserialize)]
pub struct Unsent {
    #[serde(default)]
    pub unsent: bool,
}

/// Something that can be operated. `area` is in pixels of whoever reports it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Target {
    pub name: String,
    pub area: Rect,
    /// Only sliders have one.
    pub track: Option<Track>,
    /// What else is written in the row or card that it is in.
    #[serde(default)]
    pub row: String,
    /// Whether it is there to choose one of several from.
    #[serde(default)]
    pub list: bool,
}

/// How far a slider is.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Track {
    /// From 0 to 1.
    pub value: f64,
    /// How far from the ends the middle of the knob stays.
    pub inset: f64,
}

#[derive(Debug, Deserialize)]
pub struct Around {
    pub targets: Vec<Target>,
    pub layout: Layout,
}

/// Passages of the page with the words that were looked for, the best first.
#[derive(Debug, Deserialize)]
pub struct FoundWords {
    pub found: Vec<String>,
    /// What can be operated on the page, when nothing was found.
    #[serde(default)]
    pub buttons: Vec<String>,
    /// Whether the first one has all of the words.
    #[serde(default)]
    pub complete: bool,
    /// Where the first one is on the page now.
    pub area: Option<Rect>,
    pub layout: Layout,
}

/// What to do with something that plays.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaCommand {
    Play,
    Pause,
    Mute,
    Unmute,
    Volume,
}

/// How something that plays is now.
#[derive(Debug, Deserialize)]
pub struct Media {
    pub title: String,
    pub paused: bool,
    pub muted: bool,
    pub percent: f64,
}

#[derive(Debug, Deserialize)]
pub struct Named {
    pub name: Option<String>,
    #[serde(default)]
    pub row: String,
}

#[derive(Debug, Deserialize)]
pub struct News {
    pub text: String,
    /// What has come to where it cannot be seen yet.
    #[serde(default)]
    pub below: Vec<String>,
}

/// What was chosen from a list. An open one has to be closed first.
#[derive(Debug, Deserialize)]
pub struct Chosen {
    pub chosen: String,
    pub open: bool,
}

/// What a field holds after it was filled in.
#[derive(Debug, Deserialize)]
pub struct Filled {
    pub text: String,
}

/// Where something was brought into view, if it was.
#[derive(Debug, Deserialize)]
pub struct Brought {
    pub area: Option<Rect>,
    /// Whether the page was moved for it, even if it still cannot be seen.
    #[serde(default)]
    pub scrolled: bool,
    #[serde(default)]
    pub list: bool,
    pub layout: Layout,
}

#[derive(Debug, Deserialize)]
pub struct Screenshot {
    /// Encoded as base64.
    pub jpeg: String,
}

#[derive(Debug, Deserialize)]
pub struct Revealed {
    pub rect: Rect,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Snapshot {
    pub page: Page,
    /// What the page says, or empty when it was not asked for.
    pub text: String,
    pub layout: Layout,
    pub elements: Vec<Element>,
}
