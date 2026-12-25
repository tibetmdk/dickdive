//! What the model wants done on the screen.

use serde::Deserialize;

use crate::browser::MediaCommand;
use crate::system::{Change, Setting};

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// A place or a size, as fractions of the screen.
pub type Point = (f64, f64);

#[derive(Debug, Clone, PartialEq)]
pub enum Deed {
    Click {
        at: Point,
        what: String,
        button: Button,
        times: u32,
        /// Too small to be hit by guessing.
        small: bool,
        /// What comes of it, when that is hard to undo.
        effect: Option<String>,
    },
    /// Where the target is in the enlarged picture.
    Aim {
        at: Point,
    },
    SetSlider {
        at: Point,
        what: String,
        /// From 0 to 1.
        value: f64,
    },
    SetSystem {
        setting: Setting,
        change: Change,
    },
    /// Works on something that plays in Brave, wherever its tab is.
    SetMedia {
        command: MediaCommand,
        percent: Option<f64>,
        tab: Option<String>,
    },
    Drag {
        from: Point,
        to: Point,
        what: String,
    },
    Scroll {
        at: Point,
        down: bool,
        steps: u32,
    },
    /// Goes to where some words are on the page in Brave.
    FindWords {
        words: String,
    },
    Type {
        text: String,
        /// The field it is meant for, when that was clicked for it.
        field: Option<String>,
    },
    /// Fills in fields of a page by their names.
    Fill {
        fields: Vec<(String, String)>,
    },
    Press {
        keys: Vec<String>,
        effect: String,
    },
    OpenApp {
        name: String,
    },
    /// Looks at another screen from now on.
    OtherScreen,
    OpenAddress {
        address: String,
    },
    Draw {
        at: Point,
        size: Point,
        note: String,
    },
    Wait {
        seconds: f64,
    },
    /// The request is done, or answered.
    Finish {
        answer: String,
    },
}
