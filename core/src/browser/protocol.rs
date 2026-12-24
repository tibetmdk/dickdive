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
}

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
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewport {
    pub inner_height: f64,
    pub outer_height: f64,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Tab {
    pub zoom: f64,
}

/// What is needed to turn page coordinates into window coordinates.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Page {
    pub viewport: Viewport,
    pub tab: Tab,
}

#[derive(Debug, Deserialize)]
pub struct Snapshot {
    #[serde(flatten)]
    pub page: Page,
    pub elements: Vec<Element>,
}
