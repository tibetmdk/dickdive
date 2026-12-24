//! Reads the functions declared in `request.rs` when the model calls them.

use serde::Deserialize;
use serde_json::Value;

use crate::model::{Action, Step};

#[derive(Deserialize)]
#[serde(tag = "name", content = "args", rename_all = "lowercase")]
enum Call {
    Click {
        #[serde(rename = "ref")]
        reference: u64,
    },
    Highlight {
        #[serde(rename = "ref")]
        reference: u64,
        #[serde(default)]
        note: String,
    },
    Type {
        #[serde(rename = "ref")]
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
}

/// Turns a function call into a step. Fails for unknown functions and for
/// missing arguments.
pub fn into_step(call: Value) -> serde_json::Result<Step> {
    // Left out, it means the single thing asked for has been done.
    let last = call["args"]["done"].as_bool().unwrap_or(true);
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
        let args = json!({ "ref": 4, "text": "lofi", "submit": true, "done": false });
        assert_eq!(
            step("type", args).unwrap(),
            Step::Act {
                action: typed,
                last: false
            }
        );
        assert_eq!(
            step("back", json!({ "done": true })).unwrap(),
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
    fn rejects_what_was_never_declared() {
        assert!(step("rm", json!({ "ref": 1 })).is_err());
        assert!(step("click", json!({})).is_err());
    }
}
