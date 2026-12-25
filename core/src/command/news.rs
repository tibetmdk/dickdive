//! Tells the model what has newly appeared on a page. It reads that more exactly
//! than from a picture, and still knows it many steps later.

use std::time::Duration;

use tokio::time::timeout;

use super::doer::{Doer, Done};
use crate::browser::News;
use crate::live::Deed;

/// Heavy pages take longer, and are only looked at then.
const ANSWERS: Duration = Duration::from_millis(150);

impl Doer {
    /// What the page in front shows since this was last asked.
    pub(super) async fn news(&self) -> Option<String> {
        let News { text, below } = timeout(ANSWERS, self.browser.news()).await.ok()?.ok()?;
        let mut news = String::new();
        if !text.is_empty() {
            news = format!(". Sayfada yeni yazan: “{text}”");
        }
        if !below.is_empty() {
            news = format!(
                "{news}. Aşağıda görünmeyen, kaydırmadan adıyla tıklanabilir: {}",
                below.join(", ")
            );
        }
        Some(news).filter(|news| !news.is_empty())
    }

    pub(super) async fn with_news(&self, deed: &Deed, done: Done) -> Done {
        if !matches!(deed, Deed::Click { .. } | Deed::Press { .. }) {
            return done;
        }
        let Some(news) = self.news().await else {
            return done;
        };
        let told = |text: &str| format!("{text}{news}");
        match done {
            Done::Said(text) => Done::Said(told(&text)),
            Done::Worked(text) => Done::Worked(told(&text)),
            closeup => closeup,
        }
    }
}
