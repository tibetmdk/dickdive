//! Tells the model what it can do. The names and parameters are read back in
//! `call.rs`.

use serde_json::{Value, json};

/// Looking and clicking on what was seen are never offered together: the first
/// is pointless with a picture at hand, the second impossible without one.
pub fn declare(has_screenshot: bool) -> Vec<Value> {
    let element = json!({ "type": "INTEGER", "description": "Öğenin listedeki numarası" });
    let sight = if has_screenshot {
        function(
            "click_at",
            "Listede olmayan ama görüntüde görünen bir şeye tıklar. Öğe listede varsa click kullan",
            json!({
                "point": {
                    "type": "ARRAY",
                    "items": { "type": "INTEGER" },
                    "description": "Görüntüdeki yeri: [y, x], 0-1000 arası",
                },
                "what": { "type": "STRING", "description": "Tıklanan şey, birkaç kelimeyle" },
            }),
        )
    } else {
        function("look", "Sayfanın ekran görüntüsünü ister", json!({}))
    };
    vec![
        sight,
        function("click", "Öğeye tıklar", json!({ "ref": element })),
        function(
            "highlight",
            "Öğeyi ekranda çerçeveler ve yanına not yazar",
            json!({
                "ref": element,
                "note": { "type": "STRING", "description": "En fazla altı kelimelik açıklama" },
            }),
        ),
        function(
            "type",
            "Kutudaki yazıyı silip yenisini yazar",
            json!({
                "ref": element,
                "text": { "type": "STRING" },
                "submit": { "type": "BOOLEAN", "description": "Ardından Enter'a basılsın mı" },
            }),
        ),
        function(
            "open",
            "Adresi yeni sekmede açar",
            json!({
                "url": { "type": "STRING", "description": "https ile başlayan tam adres" },
            }),
        ),
        function(
            "scroll",
            "Sayfayı yaklaşık bir ekran kaydırır",
            json!({
                "down": { "type": "BOOLEAN", "description": "Aşağı için true, yukarı için false" },
            }),
        ),
        function("wait", "Sayfa henüz yüklenmediyse biraz bekler", json!({})),
        function("back", "Önceki sayfaya döner", json!({})),
    ]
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
