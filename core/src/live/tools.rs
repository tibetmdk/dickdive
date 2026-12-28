//! Describes to the model what it can do on the screen. `deed.rs` reads its calls.

use serde_json::{Value, json};

pub fn declarations() -> Value {
    let x = json!({ "type": "INTEGER", "description": "0 sol kenar, 1000 sağ kenar" });
    let y = json!({ "type": "INTEGER", "description": "0 üst kenar, 1000 alt kenar" });
    let text = |description: &str| json!({ "type": "STRING", "description": description });
    let edge = |of: &str, name: &str| {
        let description = format!("{of} {name} kenarı, ekranın bindesi olarak");
        json!({ "type": "INTEGER", "description": description })
    };
    let side = |name: &str| edge("Öğenin", name);
    let canvas = |name: &str| edge("Boş tuvalin", name);
    let last = json!({ "type": "BOOLEAN", "description": "Kişinin istediği her şey bu adımla bitiyorsa ve sonrasında söyleyecek bir şey yoksa true, daha yapılacak varsa false" });
    json!([
        tool(
            "click",
            "Gerçek fareyle tıklar. Öğenin tam ortasını ver.",
            json!({
                "x": x, "y": y,
                "what": text("Tıklanan öğenin üzerinde yazan ad, yoksa ne olduğu"),
                "button": { "type": "STRING", "enum": ["left", "middle", "right"] },
                "times": { "type": "INTEGER", "description": "Çift tıklama için 2" },
                "small": { "type": "BOOLEAN", "description": "Hedef küçükse true: simge, ok, kutucuk, ince çubuk, küçük yazı" },
                "effect": text("Yalnızca geri alınması zor ya da başkasını etkileyen düğmelerde zorunlu: ekranda yazana göre kime ne olacağı, örneğin: Ali sunucudan atılır"),
                "last": last,
            }),
            &["x", "y", "what", "small", "last"]
        ),
        tool(
            "aim",
            "Yalnızca büyütülmüş görüntü geldiğinde: istenen hedefin o görüntüdeki yerini söyler, program oraya tıklar.",
            json!({ "x": x, "y": y }),
            &["x", "y"]
        ),
        tool(
            "set_slider",
            "Kaydırıcıyı istenen değere getirir: ses, parlaklık, video çubuğu, ayar çubukları.",
            json!({
                "x": x, "y": y,
                "what": text("Çubuğun adı ya da neyi ayarladığı"),
                "percent": { "type": "NUMBER", "description": "0 en az, 100 en çok" },
                "last": last,
            }),
            &["x", "y", "what", "percent", "last"]
        ),
        tool(
            "set_system",
            "Bilgisayarın kendi ayarını menü açmadan değiştirir. Ses için yalnızca kişi bilgisayarın sesini isterse kullan, video ve sekme sesi için set_media var.",
            json!({
                "setting": { "type": "STRING", "enum": ["volume", "microphone", "dark_mode", "night_light", "do_not_disturb"] },
                "value": text("Düzey için 0-100, göreli değişim için +10 ya da -10, açıp kapamak için on ya da off"),
                "last": last,
            }),
            &["setting", "value", "last"]
        ),
        tool(
            "set_media",
            "Brave'de çalan videoyu ya da müziği yönetir, sayfaya ya da sekmeye tıklamadan. Başka sekmedeyken de çalışır. Video, YouTube ve sekme sesi için hep bunu kullan.",
            json!({
                "action": { "type": "STRING", "enum": ["play", "pause", "mute", "unmute", "volume"] },
                "percent": { "type": "NUMBER", "description": "Yalnızca volume için: 0 en az, 100 en çok" },
                "tab": text("Kişi hangisi olduğunu söylediyse sekmenin adından ya da adresinden bir parça, örneğin youtube"),
                "last": last,
            }),
            &["action", "last"]
        ),
        tool(
            "drag",
            "Basılı tutup sürükler: taşıma, seçme. Kaydırıcı için set_slider kullan.",
            json!({
                "from_x": x, "from_y": y, "to_x": x, "to_y": y,
                "what": text("Sürüklenen şey ve amacı"),
            }),
            &["from_x", "from_y", "to_x", "to_y", "what"]
        ),
        tool(
            "scroll",
            "Verilen yerin altındaki alanı kaydırır.",
            json!({
                "x": x, "y": y,
                "direction": { "type": "STRING", "enum": ["up", "down"] },
                "steps": { "type": "INTEGER", "description": "Fare tekerleği adımı, bir ekran yaklaşık 8" },
            }),
            &["x", "y", "direction"]
        ),
        tool(
            "find_on_page",
            "Brave'deki sayfada söz arar, oraya kaydırır ve orada ne yazdığını söyler. Görünmeyen bir bilgi ya da bölüm için kaydırarak arama, bunu kullan.",
            json!({
                "words": text("Sayfada geçmesi beklenen bir iki söz, örneğin: çalışma saatleri"),
            }),
            &["words"]
        ),
        tool(
            "type_text",
            "Yazı yazar ya da açılır listeden seçer. x, y ve what verilirse önce o alana tıklar, verilmezse seçili alana yazar. Açılır listeyi tıklayıp açma: what listede görünen yazı, text seçilecek olan.",
            json!({
                "text": text("Yazılacak metin, sonunda satır sonu olmadan"),
                "x": x, "y": y,
                "what": text("Yazılacak alanın adı"),
                "replace": { "type": "BOOLEAN", "description": "Alanda yazanın yerine geçecekse true" },
                "enter": text("Yazınca enter'a basılacaksa bunun ne yapacağı, örneğin: aramayı başlatır, mesajı gönderir. Basılmayacaksa verme"),
                "last": last,
            }),
            &["text", "last"]
        ),
        tool(
            "fill_form",
            "Brave'deki sayfada birden çok alanı bir kerede doldurur, açılır listelerden de seçer. Kaydırmak ya da tıklamak gerekmez. Göndermez.",
            json!({
                "fields": {
                    "type": "ARRAY",
                    "items": {
                        "type": "OBJECT",
                        "properties": {
                            "what": text("Alanın yanında ya da içinde yazan ad, açılır listede görünen yazı"),
                            "text": text("Yazılacak metin ya da seçilecek olan"),
                        },
                        "required": ["what", "text"],
                    },
                },
                "last": last,
            }),
            &["fields", "last"]
        ),
        tool(
            "press_keys",
            "Tuşlara birlikte basar. Metin ve sayılar için type_text kullan.",
            json!({
                "keys": text("Artı ile ayrılmış: enter, escape, ctrl+l, alt+tab, super, playpause, next, previous"),
                "effect": text("Bunun ne yapacağı, örneğin: aramayı başlatır, mesajı gönderir"),
                "last": last,
            }),
            &["keys", "effect", "last"]
        ),
        tool(
            "open_app",
            "Uygulamayı açar, açıksa penceresini öne getirir.",
            json!({
                "name": text("Uygulamanın adı"),
                "last": last,
            }),
            &["name", "last"]
        ),
        tool(
            "move_app",
            "Açık bir uygulamanın penceresini başka bir ekrana taşır. O ekranı görmen gerekmez.",
            json!({
                "name": text("Uygulamanın adı"),
                "to": { "type": "STRING", "enum": ["main", "left", "right", "other"], "description": "main ana ekran, left soldaki, right sağdaki, other şu an olmadığı ekran" },
                "last": last,
            }),
            &["name", "to", "last"]
        ),
        tool(
            "close_app",
            "Açık bir uygulamayı adıyla kapatır. Uygulama kapatmanın tek yolu budur: çarpıya tıklama, alt+f4 ya da ctrl+q kullanma. Sekme ya da panel kapatmaz.",
            json!({
                "name": text("Uygulamanın adı, açık pencereler listesindeki gibi"),
                "which": { "type": "STRING", "enum": ["all", "front", "main", "left", "right"], "description": "Hangi pencereleri: all uygulamanın hepsi, front yalnızca en son kullanılan, main, left ve right o ekrandakiler" },
                "last": last,
            }),
            &["name", "which", "last"]
        ),
        tool(
            "other_screen",
            "Birden çok ekran varsa öteki ekrana geçer, sonraki görüntüler oradan gelir. Yalnızca kişi öteki ekrandan ya da monitörden söz ederse, ya da ana ekrana dönmek için kullan.",
            json!({
                "to": { "type": "STRING", "enum": ["main", "left", "right", "other"], "description": "main ana ekran, left soldaki, right sağdaki, other şu an görmediğin" },
            }),
            &["to"]
        ),
        tool(
            "open_address",
            "Adresi Brave'de açar.",
            json!({
                "url": text("https:// ile başlayan tam adres"),
                "last": last,
            }),
            &["url", "last"]
        ),
        tool(
            "show_frame",
            "Kişiye bir şeyin yerini göstermek için ekranda onu çerçeveler. Resim çizmez.",
            json!({
                "left": side("sol"), "top": side("üst"), "right": side("sağ"), "bottom": side("alt"),
                "what": text("Gösterilen öğenin üzerinde yazan ad, yoksa ne olduğu"),
                "note": text("Yanına yazılacak kısa not"),
            }),
            &["left", "top", "right", "bottom", "what", "note"]
        ),
        tool(
            "sketch",
            "Açık çizim uygulamasının tuvaline gerçek fareyle resim çizer. Bütün resmi parçalarıyla bir kerede ver.",
            json!({
                "left": canvas("sol"), "top": canvas("üst"), "right": canvas("sağ"), "bottom": canvas("alt"),
                "what": text("Ne çizildiği, örneğin: roket"),
                "parts": {
                    "type": "ARRAY",
                    "items": {
                        "type": "OBJECT",
                        "properties": {
                            "name": text("Parçanın adı, örneğin: gövde"),
                            "path": text("SVG path verisi (M L C Q A Z). Tuval 1000x1000 bir karedir: 0,0 sol üst, 1000,1000 sağ alt köşe. Yalnızca çizgiler çizilir, içi boyanmaz. Kapalı şekilleri Z ile bitir"),
                        },
                        "required": ["name", "path"],
                    },
                },
            }),
            &["left", "top", "right", "bottom", "what", "parts"]
        ),
        tool(
            "wait",
            "Yüklenen bir şeyi bekler.",
            json!({
                "seconds": { "type": "NUMBER" },
            }),
            &["seconds"]
        ),
        tool(
            "finish",
            "İstek tamamlanınca bir kez çağrılır. Bir iş yapıldıysa boş, soru sorulduysa answer ile.",
            json!({
                "answer": text("Kişi bir şey sorduysa, sohbet ettiyse ya da iş yapılamadıysa kısa cevap, bunlarda zorunlu. Bir iş yapıldıysa hiç verme"),
            }),
            &[]
        ),
    ])
}

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "parameters": { "type": "OBJECT", "properties": properties, "required": required },
    })
}
