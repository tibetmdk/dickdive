//! Everyday requests that need no model. They work at once and cost no quota.
//! Anything not recognised in full is left to the model.

use anyhow::Result;
use serde_json::{Value, json};

use super::lookup;
use super::phrase::Phrase;
use super::run::Commander;
use super::sites::{TOWARDS, leading_site};

/// Things the browser extension does on its own, one after another.
#[derive(Debug, Clone, PartialEq)]
pub struct Reflex {
    steps: Vec<(&'static str, Value)>,
    pub done: String,
}

impl Reflex {
    pub fn new(
        steps: impl IntoIterator<Item = (&'static str, Value)>,
        done: impl Into<String>,
    ) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            done: done.into(),
        }
    }
}

/// Recognises a request by its whole wording.
pub fn recognise(request: &str) -> Option<Reflex> {
    let phrase = Phrase::new(request);
    let text = phrase.words().join(" ");
    fixed(&text)
        .or_else(|| open(&text))
        .or_else(|| lookup::recognise(&phrase))
}

fn fixed(text: &str) -> Option<Reflex> {
    let media =
        |command: &str, done| Reflex::new([("media.control", json!({ "command": command }))], done);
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
            Reflex::new([("page.back", json!({}))], "Önceki sayfaya dönüldü")
        }
        "ileri" | "ileri git" => Reflex::new([("tabs.forward", json!({}))], "İleri gidildi"),
        "yenile" | "sayfayi yenile" => Reflex::new([("tabs.reload", json!({}))], "Sayfa yenilendi"),
        "asagi" | "asagi in" | "asagi kaydir" | "sayfayi asagi kaydir" => Reflex::new(
            [("page.scroll", json!({ "down": true }))],
            "Aşağı kaydırıldı",
        ),
        "yukari" | "yukari cik" | "yukari kaydir" | "sayfayi yukari kaydir" => Reflex::new(
            [("page.scroll", json!({ "down": false }))],
            "Yukarı kaydırıldı",
        ),
        "en alta in" | "en asagi in" | "sayfanin sonuna in" => {
            Reflex::new([("page.edge", json!({ "down": true }))], "Sayfanın sonu")
        }
        "en uste cik" | "en yukari cik" | "basa don" | "sayfanin basina don" => {
            Reflex::new([("page.edge", json!({ "down": false }))], "Sayfanın başı")
        }
        "yeni sekme" | "yeni sekme ac" => {
            Reflex::new([("tabs.new", json!({}))], "Yeni sekme açıldı")
        }
        "sekmeyi kapat" | "bu sekmeyi kapat" => {
            Reflex::new([("tabs.close", json!({}))], "Sekme kapatıldı")
        }
        "sonraki sekme" | "sonraki sekmeye gec" => {
            Reflex::new([("tabs.switch", json!({ "step": 1 }))], "Sonraki sekme")
        }
        "onceki sekme" | "onceki sekmeye gec" => {
            Reflex::new([("tabs.switch", json!({ "step": -1 }))], "Önceki sekme")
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
            [("tabs.open", json!({ "url": site.address }))],
            format!("{} açıldı", site.title),
        )
    })
}

impl Commander {
    pub(super) async fn react(&self, reflex: &Reflex) -> Result<String> {
        for (method, params) in &reflex.steps {
            self.browser.perform(method, params.clone()).await?;
        }
        Ok(reflex.done.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn method(request: &str) -> Option<&'static str> {
        Some(recognise(request)?.steps[0].0)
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
        assert_eq!(method("geri dön"), Some("page.back"));
        assert_eq!(method("Sayfayı yenile"), Some("tabs.reload"));
        assert_eq!(recognise("Gmail'e git").unwrap().done, "Gmail açıldı");
        assert_eq!(recognise("youtube'u aç").unwrap().done, "YouTube açıldı");
    }

    #[test]
    fn leaves_everything_else_to_the_model() {
        for request in [
            "geri dönüşüm nedir",
            "bu sayfa ne hakkında",
            "istanbul'da hava nasıl",
        ] {
            assert_eq!(recognise(request), None, "{request}");
        }
    }
}
