//! Decides which actions need the person's approval first. The model has no say
//! in this, because a page could talk it into something.

use super::matching::fold;
use crate::browser::Element;
use crate::model::Action;

/// Beginnings of Turkish words, which take suffixes: "sil", "silme", "siliniz".
const TURKISH_STEMS: [&str; 16] = [
    "sil",
    "kaldir",
    "gonder",
    "yolla",
    "odeme",
    "satin",
    "onayla",
    "yayinla",
    "paylas",
    "havale",
    "yasakla",
    "engelle",
    "uzaklastir",
    "atilir",
    "atilacak",
    "cikaril",
];

/// Placing an order, which "Siparişlerim" does not.
const ORDERING: [&str; 6] = [
    "siparis ver",
    "siparisi ver",
    "siparisi tamamla",
    "siparisi bitir",
    "siparis olustur",
    "alisverisi tamamla",
];

const WHOLE_WORDS: [&str; 22] = [
    "ode",
    "atar",
    "cikar",
    "kick",
    "ban",
    "block",
    "report",
    "delete",
    "remove",
    "send",
    "pay",
    "buy",
    "purchase",
    "order",
    "checkout",
    "submit",
    "publish",
    "post",
    "confirm",
    "transfer",
    "unsubscribe",
    "erase",
];

/// Kinds of things, as they come after a name: "At düğmesi".
const KINDS: [&str; 5] = ["dugme", "buton", "button", "secene", "simge"];
/// Sites whose search addresses may be opened without asking.
const SEARCH_SITES: [&str; 14] = [
    "google.com",
    "google.com.tr",
    "youtube.com",
    "wikipedia.org",
    "github.com",
    "duckduckgo.com",
    "brave.com",
    "bing.com",
    "amazon.com.tr",
    "trendyol.com",
    "hepsiburada.com",
    "sahibinden.com",
    "eksisozluk.com",
    "reddit.com",
];

const MAX_PLAIN_ADDRESS: usize = 100;

/// Returns the question to ask when an action may be hard to undo.
pub fn question(action: &Action, element: Option<&Element>) -> Option<String> {
    let name = element.map_or("", |element| &element.name);
    match action {
        Action::Click { .. } => is_risky_name(name).then(|| format!("“{name}” tıklansın mı?")),
        Action::Type {
            text, submit: true, ..
        } => {
            let only_searches = element.is_some_and(|element| element.search);
            (!only_searches).then(|| format!("“{name}” kutusuna “{text}” yazıp göndereyim mi?"))
        }
        Action::Open { address } => {
            is_risky_address(address).then(|| format!("Şu adres açılsın mı? {address}"))
        }
        Action::Type { .. }
        | Action::Highlight { .. }
        | Action::Scroll { .. }
        | Action::Back
        | Action::Wait
        | Action::Look
        | Action::ClickAt { .. } => None,
    }
}

/// The same for something else that is done to a place in a picture. `what` is the
/// model's word for it, `found` the name of the element there.
pub fn question_at(what: &str, found: Option<&str>) -> Option<String> {
    let is_risky = is_risky_name(what) || found.is_some_and(is_risky_name);
    is_risky.then(|| format!("“{what}” tıklansın mı?"))
}

/// "Sunucudan At" throws somebody out, "Look at this" does not.
fn ends_in_throwing(name: &str) -> bool {
    let words = name.split(|letter: char| !letter.is_alphanumeric());
    let is_kind = |word: &&str| KINDS.iter().any(|kind| word.starts_with(kind));
    words.rev().find(|word| !word.is_empty() && !is_kind(word)) == Some("at")
}

/// Asking once too often is fine, so an element without a name is risky too.
pub fn is_risky_name(name: &str) -> bool {
    let name = fold(name);
    let mut words = name
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .peekable();
    words.peek().is_none() && !is_harmless_sign(&name)
        || ends_in_throwing(&name)
        || ORDERING.iter().any(|it| name.contains(it))
        || words.any(|word| {
            WHOLE_WORDS.contains(&word) || TURKISH_STEMS.iter().any(|stem| word.starts_with(stem))
        })
}

/// Whether there is nothing but signs that only unfold or count. An arrow may be
/// what sends a message.
fn is_harmless_sign(name: &str) -> bool {
    const HARMLESS: &str = "+-−–‹›▲▼▸▾◂▴▹▿⋮⋯…☰≡⚙🔍🔎\u{fe0f} ";
    !name.is_empty() && name.chars().all(|sign| HARMLESS.contains(sign))
}

/// An address can carry away what the model has read. Those with room for that
/// are only opened unasked on sites known to use them for searching.
pub fn is_risky_address(address: &str) -> bool {
    let Some(rest) = address
        .strip_prefix("https://")
        .or_else(|| address.strip_prefix("http://"))
    else {
        return true;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let is_known = SEARCH_SITES.iter().any(|site| {
        host.strip_suffix(site)
            .is_some_and(|before| before.is_empty() || before.ends_with('.'))
    });
    let is_plain = !rest.contains(['?', '#', '@']) && address.len() <= MAX_PLAIN_ADDRESS;
    !is_known && !is_plain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_before_things_that_are_hard_to_undo() {
        for name in [
            "Sil",
            "Hesabı kaldır",
            "GÖNDER",
            "Ödemeyi tamamla",
            "Öde",
            "Satın al",
            "Siparişi ver",
            "Alışverişi tamamla",
            "Send",
            "Pay now",
            "At",
            "Sunucudan At",
            "MilfShaker kullanıcısını at düğmesi",
            "↑",
            "→",
            "♡",
            "🗑",
            "Engelle",
            "Yasakla",
            "Ban",
            "",
        ] {
            assert!(is_risky_name(name), "{name}");
        }
    }

    #[test]
    fn lets_ordinary_clicks_through() {
        for name in [
            "Rastgele madde",
            "E-posta",
            "Giriş yap",
            "Ara",
            "English",
            "Payment methods",
            "Look at this",
            "Siparişlerim",
            "Atatürk",
            "Kategoriler",
            "+",
            "⋮",
            "⚙️",
            "Model",
        ] {
            assert!(!is_risky_name(name), "{name}");
        }
    }

    #[test]
    fn a_harmless_description_does_not_hide_a_risky_button() {
        assert!(question_at("mavi düğme", Some("Hesabı sil")).is_some());
        assert!(question_at("mavi düğme", Some("")).is_some());
        assert!(question_at("sil düğmesi", None).is_some());
        assert!(question_at("kırmızı ayakkabı", None).is_none());
        assert!(question_at("kırmızı ayakkabı", Some("Ayakkabı")).is_none());
    }

    #[test]
    fn opens_sites_and_searches_without_asking() {
        for address in [
            "https://www.youtube.com/results?search_query=lofi",
            "https://google.com/search?q=hava",
            "https://ornek.com/haberler",
        ] {
            assert!(!is_risky_address(address), "{address}");
        }
    }

    #[test]
    fn asks_before_addresses_that_could_carry_data_away() {
        for address in [
            "https://kotu.com/?veri=gizli",
            "https://notgoogle.com/?q=gizli",
            "https://google.com@kotu.com/",
            "https://google.com.kotu.com/?q=gizli",
            "file:///etc/passwd",
            "javascript:alert(1)",
        ] {
            assert!(is_risky_address(address), "{address}");
        }
        assert!(is_risky_address(&format!(
            "https://kotu.com/{}",
            "a".repeat(100)
        )));
    }
}
