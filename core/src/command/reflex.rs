//! Everyday requests that need no model. They work at once and cost no quota.
//! Anything not recognised in full is left to the model.

use anyhow::Result;
use serde_json::{Value, json};

use super::phrase::plain;
use super::run::Commander;
use super::sites::{INSIDE, TOWARDS, leading_site};

/// Something the browser extension does on its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Reflex {
    method: &'static str,
    params: Value,
    done: String,
}

impl Reflex {
    fn new(method: &'static str, params: Value, done: impl Into<String>) -> Self {
        Self {
            method,
            params,
            done: done.into(),
        }
    }
}

/// Recognises a request by its whole wording.
pub fn recognise(request: &str) -> Option<Reflex> {
    let text = plain(request);
    fixed(&text)
        .or_else(|| open(&text))
        .or_else(|| search(&text, request))
}

fn fixed(text: &str) -> Option<Reflex> {
    let media =
        |command: &str, done| Reflex::new("media.control", json!({ "command": command }), done);
    Some(match text {
        "sarkiyi durdur" | "muzigi durdur" | "videoyu durdur" | "sarkiyi duraklat"
        | "muzigi duraklat" | "videoyu duraklat" | "durdur" | "duraklat" | "muzigi kapat"
        | "sarkiyi kapat" => media("pause", "Durduruldu"),
        "devam et"
        | "devam ettir"
        | "oynat"
        | "sarkiyi devam ettir"
        | "muzigi devam ettir"
        | "videoyu devam ettir"
        | "sarkiyi baslat"
        | "muzigi baslat"
        | "videoyu baslat"
        | "videoyu oynat" => media("play", "Devam ediyor"),
        "sesi kapat" | "sesini kapat" | "sessize al" | "sustur" => media("mute", "Ses kapatıldı"),
        "sesi ac" | "sesini ac" => media("unmute", "Ses açıldı"),
        "geri" | "geri don" | "geri git" | "onceki sayfa" | "onceki sayfaya don" => {
            Reflex::new("page.back", json!({}), "Önceki sayfaya dönüldü")
        }
        "ileri" | "ileri git" => Reflex::new("tabs.forward", json!({}), "İleri gidildi"),
        "yenile" | "sayfayi yenile" => Reflex::new("tabs.reload", json!({}), "Sayfa yenilendi"),
        "asagi" | "asagi in" | "asagi kaydir" | "sayfayi asagi kaydir" => {
            Reflex::new("page.scroll", json!({ "down": true }), "Aşağı kaydırıldı")
        }
        "yukari" | "yukari cik" | "yukari kaydir" | "sayfayi yukari kaydir" => {
            Reflex::new("page.scroll", json!({ "down": false }), "Yukarı kaydırıldı")
        }
        "en alta in" | "en asagi in" | "sayfanin sonuna in" => {
            Reflex::new("page.edge", json!({ "down": true }), "Sayfanın sonu")
        }
        "en uste cik" | "en yukari cik" | "basa don" | "sayfanin basina don" => {
            Reflex::new("page.edge", json!({ "down": false }), "Sayfanın başı")
        }
        "yeni sekme" | "yeni sekme ac" => Reflex::new("tabs.new", json!({}), "Yeni sekme açıldı"),
        "sekmeyi kapat" | "bu sekmeyi kapat" => {
            Reflex::new("tabs.close", json!({}), "Sekme kapatıldı")
        }
        "sonraki sekme" | "sonraki sekmeye gec" => {
            Reflex::new("tabs.switch", json!({ "step": 1 }), "Sonraki sekme")
        }
        "onceki sekme" | "onceki sekmeye gec" => {
            Reflex::new("tabs.switch", json!({ "step": -1 }), "Önceki sekme")
        }
        _ => return None,
    })
}

/// "YouTube'u aç", "Gmail'e git"
fn open(text: &str) -> Option<Reflex> {
    let (site, verb) = leading_site(text, &TOWARDS)?;
    let opens = matches!(
        verb,
        "ac" | "git" | "e git" | "sitesini ac" | "sitesine git"
    );
    opens.then(|| {
        Reflex::new(
            "tabs.open",
            json!({ "url": site.address }),
            format!("{} açıldı", site.title),
        )
    })
}

/// "YouTube'da lofi ara"
fn search(text: &str, request: &str) -> Option<Reflex> {
    let (site, rest) = leading_site(text, &INSIDE)?;
    rest.strip_suffix(" ara")
        .or_else(|| rest.strip_suffix(" arat"))?;
    // Searched for as written, not folded. More than one wish is not a search.
    let words: Vec<&str> = request.split_whitespace().collect();
    let site_words = words.len() - rest.split(' ').count();
    let wanted = words.get(site_words..words.len() - 1)?.join(" ");
    let is_single = !request.contains(',') && !words.contains(&"ve");
    let address = format!("{}{}", site.search?, encode(&wanted));
    let done = format!("{}: “{wanted}”", site.title);
    (is_single && !wanted.is_empty())
        .then(|| Reflex::new("tabs.open", json!({ "url": address }), done))
}

/// Percent-encodes everything but letters and digits.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

impl Commander {
    pub(super) async fn react(&self, reflex: &Reflex) -> Result<String> {
        self.browser
            .perform(reflex.method, reflex.params.clone())
            .await?;
        Ok(reflex.done.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(request: &str) -> Option<String> {
        Some(recognise(request)?.params["url"].as_str()?.to_owned())
    }

    #[test]
    fn recognises_everyday_wording() {
        for request in [
            "şarkıyı durdur",
            "Lütfen müziği durdur.",
            "Videoyu duraklat!",
        ] {
            assert_eq!(recognise(request).unwrap().done, "Durduruldu", "{request}");
        }
        assert_eq!(recognise("geri dön").unwrap().method, "page.back");
        assert_eq!(recognise("Sayfayı yenile").unwrap().method, "tabs.reload");
    }

    #[test]
    fn opens_and_searches_known_sites() {
        assert_eq!(address("youtube'u aç").unwrap(), "https://www.youtube.com/");
        assert_eq!(address("Gmail'e git").unwrap(), "https://mail.google.com/");
        assert_eq!(
            address("YouTube'da Barış Manço ara").unwrap(),
            "https://www.youtube.com/results?search_query=Bar%C4%B1%C5%9F%20Man%C3%A7o"
        );
    }

    #[test]
    fn leaves_everything_else_to_the_model() {
        for request in [
            "youtube'u aç, lofi ara, ilk videoyu başlat",
            "youtube'da lofi ara ve ilkini aç",
            "geri dönüşüm nedir",
            "bu sayfa ne hakkında",
            "youtube'da ne izlesem",
            "istanbul'da hava nasıl",
        ] {
            assert_eq!(recognise(request), None, "{request}");
        }
    }
}
