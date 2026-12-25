//! What is asked once more before a request ends.

use super::progress::{ask_for_all, is_all_done};
use super::questions::wants_words;
use super::watch::Watch;

/// The model ends without a word after a step that did nothing. The person would
/// take that for done.
const IN_VAIN: &str = "Son adımın ekranda bir şey değiştirmedi. İstenen gerçekten oldu mu? Olduysa finish'i yeniden çağır. Olmadıysa başka bir yol dene, sayfada olması gerekeni find_on_page ile ara. Yapılamıyorsa nedenini finish'in answer alanına yaz.";
const UNANSWERED: &str = "Kişi bir şey sordu ama cevap vermedin. Cevabı finish'in answer alanına yaz, başka bir şeye dokunma.";
impl Watch {
    /// Returns what the model has to look at again before it may end like this.
    pub(super) async fn doubt(&mut self, answer: &str) -> Option<String> {
        let request = self.talk.request.trim().to_owned();
        let wants_words = wants_words(&request);
        if !answer.is_empty() || self.is_checked || !(wants_words || self.queue.has_begun()) {
            return None;
        }
        self.is_checked = true;
        let is_finished = self.course.is_finished().await;
        let check = match self.queue.is_in_vain {
            true => Some(IN_VAIN.to_owned()),
            false if wants_words => Some(UNANSWERED.to_owned()),
            false if is_finished == Some(true) => return None,
            false => self.queue.left_out(&request).map(|it| left_out(&it)),
        };
        if let Some(check) = check {
            return Some(format!("İstek: {request}\n{check}"));
        }
        let apps = self.doer.hand.running_apps().await.unwrap_or_default();
        match is_finished {
            Some(false) => Some(ask_for_all(&request, &apps)),
            _ => is_all_done(&request, &apps),
        }
    }
}

fn left_out(thing: &str) -> String {
    format!(
        "Kişi son olarak şunu da istedi: “{thing}”. Adımlarında bu görünmüyor. Olmadıysa şimdi yap, gerekirse find_on_page ile ara. Olduysa finish'i yeniden çağır. Yapılamıyorsa nedenini answer alanına yaz."
    )
}
