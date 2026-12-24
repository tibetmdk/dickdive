//! Builds the request body.

use serde_json::{Value, json};

use super::functions;
use crate::model::{Effort, Prompt};

pub fn body(prompt: &Prompt, effort: Effort) -> Value {
    let thinking = match effort {
        Effort::Quick => "minimal",
        Effort::Careful => "low",
    };
    let mut parts = vec![json!({ "text": prompt.message })];
    if let Some(screenshot) = &prompt.screenshot {
        let image = json!({ "mimeType": "image/jpeg", "data": screenshot.jpeg });
        parts.insert(0, json!({ "inlineData": image }));
    }
    let functions = functions::declare(prompt.screenshot.is_some());
    json!({
        "systemInstruction": { "parts": [{ "text": prompt.instructions }] },
        "contents": [{ "role": "user", "parts": parts }],
        "tools": [{ "functionDeclarations": functions }],
        "generationConfig": { "thinkingConfig": { "thinkingLevel": thinking } },
    })
}
