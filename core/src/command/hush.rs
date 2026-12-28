//! Silences what plays in the browser while the person speaks, so that the
//! microphone does not hear it. Whoever wears headphones goes on listening.

use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::process::Command;
use tokio::sync::Mutex;
use tokio::time::timeout;

use crate::browser::BrowserLink;

/// Outputs that only the person hears, as PipeWire calls them.
const PRIVATE: [&str; 2] = ["headphones", "headset"];
const PATIENCE: Duration = Duration::from_millis(500);

#[derive(Clone)]
pub struct Hush {
    browser: BrowserLink,
    is_wanted: Arc<AtomicBool>,
    /// What the browser was told last.
    is_on: Arc<Mutex<bool>>,
}

impl Hush {
    pub fn new(browser: BrowserLink) -> Self {
        Self {
            browser,
            is_wanted: Arc::default(),
            is_on: Arc::default(),
        }
    }

    /// Nothing waits for it, for the browser may not be there.
    pub fn set(&self, is_wanted: bool) {
        if self.is_wanted.swap(is_wanted, Ordering::SeqCst) != is_wanted {
            let hush = self.clone();
            tokio::spawn(async move { hush.settle().await });
        }
    }

    /// Every change is settled one after the other, so the last one holds.
    async fn settle(&self) {
        let mut is_on = self.is_on.lock().await;
        let is_wanted = || self.is_wanted.load(Ordering::SeqCst);
        let is_meant = is_wanted() && !is_private().await && is_wanted();
        if std::mem::replace(&mut *is_on, is_meant) == is_meant {
            return;
        }
        tracing::debug!(is_on = is_meant, "silencing what plays");
        let method = if is_meant {
            "media.hush"
        } else {
            "media.unhush"
        };
        let _ = self.browser.perform(method, json!({})).await;
    }
}

/// Whether the sound goes to headphones. Not known counts as no.
async fn is_private() -> bool {
    let dump = Command::new("pw-dump")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    let Ok(Ok(dump)) = timeout(PATIENCE, dump).await else {
        return false;
    };
    let output = serde_json::from_slice::<Vec<Value>>(&dump.stdout);
    let output = output.ok().and_then(|objects| output_of(&objects));
    tracing::debug!(output, "the sound goes to");
    output.is_some_and(|output| PRIVATE.contains(&output.as_str()))
}

/// What kind of output is in use: "headphones", "speaker", "hdmi".
fn output_of(objects: &[Value]) -> Option<String> {
    let props = |object: &Value| object["info"]["props"].clone();
    let sink = objects
        .iter()
        .filter_map(|object| object["metadata"].as_array())
        .flatten()
        .find(|entry| entry["key"] == "default.audio.sink")?["value"]["name"]
        .clone();
    let sink = objects
        .iter()
        .map(props)
        .find(|props| props["media.class"] == "Audio/Sink" && props["node.name"] == sink)?;
    let device = objects
        .iter()
        .find(|object| object["id"].is_u64() && object["id"] == sink["device.id"])?;
    let part = &sink["card.profile.device"];
    let routes = device["info"]["params"]["Route"].as_array()?;
    let route = routes.iter().find(|route| {
        route["direction"] == "Output" && (part.is_null() || route["device"] == *part)
    })?;
    // A list of names and values, one after the other.
    let info = route["info"].as_array()?;
    let at = info.iter().position(|it| it == "port.type")?;
    info.get(at + 1)?.as_str().map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_where_the_sound_goes() {
        let route = |direction: &str, device: u32, kind: &str| json!({ "direction": direction, "device": device, "info": [1, "port.type", kind] });
        let sink = |name: &str, part: u32| {
            json!({ "id": 80 + part, "info": { "props": {
                "media.class": "Audio/Sink", "node.name": name, "device.id": 83, "card.profile.device": part
            } } })
        };
        let desk = |default: &str| {
            vec![
                json!({ "id": 40, "metadata": [{ "key": "default.audio.sink", "value": { "name": default } }] }),
                json!({ "id": 83, "info": { "props": {}, "params": { "Route": [
                    route("Input", 1, "mic"), route("Output", 1, "headphones"), route("Output", 2, "speaker")
                ] } } }),
                sink("airpods", 1),
                sink("box", 2),
            ]
        };
        assert_eq!(output_of(&desk("airpods")).unwrap(), "headphones");
        assert_eq!(output_of(&desk("box")).unwrap(), "speaker");
        assert_eq!(output_of(&desk("gone")), None);
    }
}
