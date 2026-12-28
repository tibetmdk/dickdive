//! Waits until the page that a step has led to is there. Shown one that is still
//! loading, the model takes it for the wrong page and clicks once more.

use std::time::Duration;

use tokio::time::timeout;

use super::doer::Doer;
use super::effect::loading_keys;
use super::matching::fold;
use crate::browser::Whereabouts;
use crate::live::Deed;

/// Asked before every click, so it must not hold that up.
const ANSWERS: Duration = Duration::from_millis(150);
/// Slower pages are looked at as they are.
const LONGEST: Duration = Duration::from_secs(4);

const ALREADY_OPEN: &str = "tıklanmadı: buna az önce tıkladın ve sayfası açıldı, bir daha tıklamak yapılanı bozabilir. Görüntüye yeniden bak. İstenen açıldıysa finish'i çağır. Gerçekten bir kez daha gerekiyorsa yeniden çağır";

/// What the last click has opened.
#[derive(Debug, Default)]
pub struct Opened {
    /// The name of what was clicked, until something else is done.
    by: Option<String>,
    /// The model was told once during this request, and may know better.
    is_told: bool,
}

impl Opened {
    pub fn start_over(&mut self) {
        *self = Self::default();
    }

    /// Returns why the same thing is not clicked again right away.
    pub fn object(&mut self, deed: &Deed) -> Option<&'static str> {
        let Deed::Click { what, .. } = deed else {
            return None;
        };
        let is_same = self.by.as_ref().is_some_and(|by| *by == fold(what));
        if !is_same || self.is_told {
            return None;
        }
        self.is_told = true;
        Some(ALREADY_OPEN)
    }

    /// Remembers what has just been done.
    fn note(&mut self, deed: &Deed, has_opened: bool) {
        self.by = match deed {
            Deed::Click { what, .. } if has_opened => Some(fold(what)),
            _ => None,
        };
    }
}

impl Doer {
    /// Where the browser is before a deed that may lead somewhere else.
    pub(super) async fn whereabouts(&self, deed: &Deed) -> Option<Whereabouts> {
        if !matches!(deed, Deed::Click { .. }) && loading_keys(deed).is_none() {
            return None;
        }
        timeout(ANSWERS, self.browser.whereabouts())
            .await
            .ok()?
            .ok()
    }

    /// Waits for the page when the deed has led away from where the browser was.
    pub(super) async fn arrive(&self, deed: &Deed, left: Option<Whereabouts>) {
        let has_opened = match left {
            Some(left) => self.has_arrived(&left).await,
            None => false,
        };
        self.opened.lock().unwrap().note(deed, has_opened);
    }

    async fn has_arrived(&self, left: &Whereabouts) -> bool {
        match timeout(LONGEST, self.browser.arrive(left)).await {
            Ok(Ok(has_moved)) => {
                if has_moved {
                    tracing::info!("the page is there");
                }
                has_moved
            }
            Ok(Err(error)) => {
                tracing::debug!("nobody knows whether a page was opened: {error:#}");
                false
            }
            // It is only waited for that long when there is another page.
            Err(_) => {
                tracing::info!("the page is still loading");
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::live::Call;

    fn click(what: &str) -> Deed {
        let args = json!({ "x": 1, "y": 1, "what": what });
        let (id, name) = (String::new(), "click".to_owned());
        Deed::read(&Call { id, name, args }).unwrap()
    }

    #[test]
    fn questions_a_second_click_only_once() {
        let mut opened = Opened::default();
        let video = click("Gözlük Videosu");
        assert!(opened.object(&video).is_none());
        opened.note(&video, true);
        assert!(opened.object(&click("Beğen")).is_none());
        assert!(opened.object(&click("gözlük videosu")).is_some());
        assert!(opened.object(&video).is_none(), "the model insists");
        // The next pages of a list are opened without asking again.
        opened.note(&video, true);
        assert!(opened.object(&video).is_none());
    }

    #[test]
    fn clicks_that_open_nothing_may_be_repeated() {
        let mut opened = Opened::default();
        let heart = click("Beğen");
        opened.note(&heart, false);
        assert!(opened.object(&heart).is_none());
        opened.note(&heart, true);
        opened.note(&click("Kapat"), false);
        assert!(
            opened.object(&heart).is_none(),
            "something else came between"
        );
    }
}
