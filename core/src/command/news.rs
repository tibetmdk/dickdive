//! Tells the model what has newly appeared on a page. It reads that more exactly
//! than from a picture, and still knows it many steps later.

use std::time::Duration;

use tokio::time::timeout;

use super::doer::{Doer, Done};
use crate::live::Deed;

/// Heavy pages take longer, and are only looked at then.
const ANSWERS: Duration = Duration::from_millis(150);

impl Doer {
    /// What the page in front shows since this was last asked.
    pub(super) async fn news(&self) -> Option<String> {
        let text = timeout(ANSWERS, self.browser.news()).await.ok()?.ok()?;
        Some(text).filter(|text| !text.is_empty())
    }

    pub(super) async fn with_news(&self, deed: &Deed, done: Done) -> Done {
        if !matches!(deed, Deed::Click { .. } | Deed::Press { .. }) {
            return done;
        }
        let Some(news) = self.news().await else {
            return done;
        };
        let told = |text: &str| format!("{text}. Sayfada yeni yazan: “{news}”");
        match done {
            Done::Said(text) => Done::Said(told(&text)),
            Done::Worked(text) => Done::Worked(told(&text)),
            closeup => closeup,
        }
    }
}
