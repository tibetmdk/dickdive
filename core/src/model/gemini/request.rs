//! Builds the request body.

use serde_json::{Value, json};

use crate::model::Prompt;

pub const CLICK: &str = "click";
pub const HIGHLIGHT: &str = "highlight";

pub fn body(prompt: &Prompt) -> Value {
    json!({
        "systemInstruction": { "parts": [{ "text": prompt.instructions }] },
        "contents": [{ "role": "user", "parts": [{ "text": prompt.message }] }],
        "tools": [{ "functionDeclarations": [
            function(CLICK, "Öğeye tıklar", json!({
                "ref": { "type": "INTEGER", "description": "Öğenin listedeki numarası" },
            })),
            function(HIGHLIGHT, "Öğeyi ekranda çerçeveler ve yanına not yazar", json!({
                "ref": { "type": "INTEGER", "description": "Öğenin listedeki numarası" },
                "note": { "type": "STRING", "description": "En fazla altı kelimelik açıklama" },
            })),
        ] }],
        // Thinking costs more time than it is worth for picking a button.
        "generationConfig": { "thinkingConfig": { "thinkingLevel": "minimal" } },
    })
}

/// Declares a function whose parameters are all required.
fn function(name: &str, description: &str, properties: Value) -> Value {
    let required: Vec<&String> = properties
        .as_object()
        .into_iter()
        .flat_map(|map| map.keys())
        .collect();
    json!({
        "name": name,
        "description": description,
        "parameters": { "type": "OBJECT", "properties": properties, "required": required },
    })
}
