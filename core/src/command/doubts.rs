//! What is asked once more before a request ends.

use std::time::Duration;

use super::matching::fold;
use super::progress::is_all_done;
use super::questions::wants_words;
use super::watch::Watch;
use crate::shell::Bubble;

/// The model ends without a word after a step that did nothing. The person would
/// take that for done.
const IN_VAIN: &str = "Son adımın ekranda bir şey değiştirmedi. İstenen gerçekten oldu mu? Olduysa finish'i yeniden çağır. Olmadıysa başka bir yol dene, sayfada olması gerekeni find_on_page ile ara. Yapılamıyorsa nedenini finish'in answer alanına yaz.";
const UNANSWERED: &str = "Kişi bir şey sordu ama cevap vermedin. Cevabı finish'in answer alanına yaz, başka bir şeye dokunma.";
/// What it looks for may be behind our own bubble.
const UNCOVERED: &str = "Balonun yazıları kalktı, altında kalan yer şimdi görünüyor. Görüntüye baştan sona bir kez daha bak: aradığın orada mı? Oradaysa devam et. Değilse aynı cevabı finish ile yeniden ver.";
/// Until then the bubble can still be seen in pictures.
const BUBBLE_LEAVES: Duration = Duration::from_millis(300);

/// Beginnings of words that say that something is not there.
const MISSING: [&str; 7] = [
    "bulunam", "bulam", "bulunmu", "gorunmu", "goremi", "goremed", "yazmiyor",
];

impl Watch {
    /// Returns what the model has to look at again before it may end like this.
    pub(super) async fn doubt(&mut self, answer: &str) -> Option<String> {
        let request = self.talk.request.trim().to_owned();
        if says_missing(answer) && !self.is_uncovered {
            self.is_uncovered = true;
            let nothing = Bubble::Working(String::new());
            self.overlay().show_asked("", nothing);
            tokio::time::sleep(BUBBLE_LEAVES).await;
            return Some(format!("İstek: {request}\n{UNCOVERED}"));
        }
        let wants_words = wants_words(&request);
        if !answer.is_empty() || self.is_checked || !(wants_words || self.queue.has_begun()) {
            return None;
        }
        self.is_checked = true;
        let check = match self.queue.is_in_vain {
            true => Some(IN_VAIN.to_owned()),
            false if wants_words => Some(UNANSWERED.to_owned()),
            false => self.queue.left_out(&request).map(|it| left_out(&it)),
        };
        if let Some(check) = check {
            return Some(format!("İstek: {request}\n{check}"));
        }
        let apps = self.doer.hand.running_apps().await.unwrap_or_default();
        is_all_done(&request, &apps)
    }
}

fn says_missing(answer: &str) -> bool {
    let answer = fold(answer);
    let mut words = answer.split(|letter: char| !letter.is_alphanumeric());
    words.any(|word| word == "yok" || MISSING.iter().any(|it| word.starts_with(it)))
}

fn left_out(thing: &str) -> String {
    format!(
        "Kişi son olarak şunu da istedi: “{thing}”. Adımlarında bu görünmüyor. Olmadıysa şimdi yap, gerekirse find_on_page ile ara. Olduysa finish'i yeniden çağır. Yapılamıyorsa nedenini answer alanına yaz."
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_when_something_was_not_found() {
        for answer in [
            "Sayfada yeşil çanta bulunamadığı için işlem yapılamadı.",
            "Mor çizme bu sitede bulunmuyor.",
            "Öyle bir düğme yok.",
        ] {
            assert!(says_missing(answer), "{answer}");
        }
        for answer in ["", "Gri battaniye 455 TL.", "Hafta içi 18.45'te kapanıyor."] {
            assert!(!says_missing(answer), "{answer}");
        }
    }
}
