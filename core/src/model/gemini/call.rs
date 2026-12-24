//! Reads the functions declared in `request.rs` when the model calls them.

use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::model::{Action, Step};

#[derive(Deserialize)]
#[serde(tag = "name", content = "args", rename_all = "lowercase")]
enum Call {
    Click {
        #[serde(rename = "ref", deserialize_with = "number")]
        reference: u64,
    },
    Highlight {
        #[serde(rename = "ref", deserialize_with = "number")]
        reference: u64,
        #[serde(default)]
        note: String,
    },
    Type {
        #[serde(rename = "ref", deserialize_with = "number")]
        reference: u64,
        text: String,
        #[serde(default)]
        submit: bool,
    },
    Open {
        url: String,
    },
    Scroll {
        down: bool,
    },
    Back {},
    Wait {},
}

/// The model sometimes writes a number as text.
fn number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u64, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Number(u64),
        Text(String),
    }
    match Written::deserialize(deserializer)? {
        Written::Number(number) => Ok(number),
        Written::Text(text) => text.trim().parse().map_err(D::Error::custom),
    }
}

/// Turns a function call into a step. Fails for unknown functions and for
/// missing arguments.
pub fn into_step(call: Value) -> serde_json::Result<Step> {
    // Left out, it means the single thing asked for has been done.
    let remaining = call["args"]["remaining"].as_str().unwrap_or_default();
    let last = remaining.trim().is_empty();
    let action = match serde_json::from_value(call)? {
        Call::Click { reference } => Action::Click { reference },
        Call::Highlight { reference, note } => Action::Highlight { reference, note },
        Call::Type {
            reference,
            text,
            submit,
        } => Action::Type {
            reference,
            text,
            submit,
        },
        Call::Open { url } => Action::Open { address: url },
        Call::Scroll { down } => Action::Scroll { down },
        Call::Back {} => Action::Back,
        Call::Wait {} => Action::Wait,
    };
    Ok(Step::Act { action, last })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn step(name: &str, args: Value) -> serde_json::Result<Step> {
        into_step(json!({ "name": name, "args": args, "id": "x" }))
    }

    #[test]
    fn reads_every_function() {
        let typed = Action::Type {
            reference: 4,
            text: "lofi".into(),
            submit: true,
        };
        let args = json!({ "ref": 4, "text": "lofi", "submit": true, "remaining": "sonucu aç" });
        assert_eq!(
            step("type", args).unwrap(),
            Step::Act {
                action: typed,
                last: false
            }
        );
        assert_eq!(
            step("back", json!({ "remaining": "" })).unwrap(),
            Step::Act {
                action: Action::Back,
                last: true
            },
        );
        assert_eq!(
            step("click", json!({ "ref": 3 })).unwrap(),
            Step::Act {
                action: Action::Click { reference: 3 },
                last: true
            },
        );
    }

    #[test]
    fn accepts_a_number_written_as_text() {
        let expected = step("click", json!({ "ref": 25 })).unwrap();
        assert_eq!(step("click", json!({ "ref": "25" })).unwrap(), expected);
    }

    #[test]
    fn rejects_what_was_never_declared() {
        assert!(step("rm", json!({ "ref": 1 })).is_err());
        assert!(step("click", json!({})).is_err());
    }
}
