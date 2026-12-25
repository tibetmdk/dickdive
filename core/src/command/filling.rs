//! Fills in several fields of a page at once.

use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use tokio::time::sleep;

use super::doer::Doer;
use crate::shell::BROWSER_CLASS;

/// A page that was scrolled needs this long to be where it says.
const SCROLLS: Duration = Duration::from_millis(50);

impl Doer {
    /// The page writes itself, and the pointer shows where. Pasting one text after
    /// the other would take much longer.
    pub(super) async fn fill(&self, fields: &[(String, String)]) -> Result<String> {
        let front = self.hand.front_window().await?;
        ensure!(
            front.class == BROWSER_CLASS,
            "bu yalnızca Brave'de olur, alanlara type_text ile tek tek yaz"
        );
        self.approved.lock().unwrap().page_scrolled();
        let mut filled = Vec::new();
        for (what, text) in fields {
            match self.fill_in(what, text).await {
                Ok(text) => filled.push(format!("“{what}”: {text}")),
                Err(error) if filled.is_empty() => bail!("{error:#}"),
                Err(error) => bail!("{error:#}. Doldurulanlar: {}", filled.join(", ")),
            }
        }
        Ok(format!("dolduruldu, {}", filled.join(", ")))
    }

    async fn fill_in(&self, what: &str, text: &str) -> Result<String> {
        let place = self.browser.find_field(what).await?;
        let area = place.area.context("alanın yeri belli değil")?;
        sleep(SCROLLS).await;
        let area = self.overlay.locate(place.layout, area).await?;
        let spot = (area.x + area.width / 2.0, area.y + area.height / 2.0);
        self.hand.point(spot).await?;
        *self.pointer.lock().unwrap() = Some(spot);
        self.browser.fill_in(what, text).await
    }
}
