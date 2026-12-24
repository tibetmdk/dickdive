//! Builds the request body.

use serde_json::{Value, json};

use crate::model::{Effort, Prompt};

pub fn body(prompt: &Prompt, effort: Effort) -> Value {
    let thinking = match effort {
        Effort::Quick => "minimal",
        Effort::Careful => "low",
    };
    json!({
        "systemInstruction": { "parts": [{ "text": prompt.instructions }] },
        "contents": [{ "role": "user", "parts": [{ "text": prompt.message }] }],
        "tools": [{ "functionDeclarations": functions() }],
        "generationConfig": { "thinkingConfig": { "thinkingLevel": thinking } },
    })
}

/// The names and parameters here are read back in `call.rs`.
fn functions() -> Value {
    let element = json!({ "type": "INTEGER", "description": "Öğenin listedeki numarası" });
    json!([
        function("click", "Öğeye tıklar", json!({ "ref": element })),
        function(
            "highlight",
            "Öğeyi ekranda çerçeveler ve yanına not yazar",
            json!({
                "ref": element,
                "note": { "type": "STRING", "description": "En fazla altı kelimelik açıklama" },
            })
        ),
        function(
            "type",
            "Kutudaki yazıyı silip yenisini yazar",
            json!({
                "ref": element,
                "text": { "type": "STRING" },
                "submit": { "type": "BOOLEAN", "description": "Ardından Enter'a basılsın mı" },
            })
        ),
        function(
            "open",
            "Adresi yeni sekmede açar",
            json!({
                "url": { "type": "STRING", "description": "https ile başlayan tam adres" },
            })
        ),
        function(
            "scroll",
            "Sayfayı yaklaşık bir ekran kaydırır",
            json!({
                "down": { "type": "BOOLEAN", "description": "Aşağı için true, yukarı için false" },
            })
        ),
        function("wait", "Sayfa henüz yüklenmediyse biraz bekler", json!({})),
        function("back", "Önceki sayfaya döner", json!({})),
    ])
}

/// Declares a function whose parameters are all required. Every function also
/// says what is left to do, which saves asking once more when nothing is. Naming
/// the rest works better than a yes or no: it makes the model reread the request.
fn function(name: &str, description: &str, mut properties: Value) -> Value {
    properties["remaining"] = json!({
        "type": "STRING",
        "description": "Bu işlemden sonra isteğin yapılmamış kısmı, birkaç kelimeyle. Hiçbir şey kalmıyorsa boş",
    });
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
