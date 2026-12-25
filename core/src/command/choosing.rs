//! Chooses from lists that unfold on a page.

use anyhow::{Result, ensure};

use super::doer::{Doer, Done};
use crate::live::Deed;

impl Doer {
    /// Chooses the text when it was to be written into such a list. Returns
    /// nothing when that is no list.
    pub(super) async fn choose(&self, deeds: &[Deed]) -> Result<Option<Done>> {
        let [Deed::Click { at, what, .. }, rest @ ..] = deeds else {
            return Ok(None);
        };
        let text = rest.iter().find_map(|deed| match deed {
            Deed::Type { text, .. } => Some(text),
            _ => None,
        });
        let (Some(text), guess) = (text, self.on_screen(*at)) else {
            return Ok(None);
        };
        let found = self.find(guess, what, what, false).await;
        let Some(found) = found.filter(|found| found.list) else {
            return Ok(None);
        };
        // The pointer shows what is changed, but opening the list would hide it.
        self.hand.point(found.spot).await?;
        *self.pointer.lock().unwrap() = Some(found.spot);
        let layout = self.browser.focus().await?.layout;
        let Some(place) = self.overlay.page_at(layout, found.spot).await else {
            return Ok(None);
        };
        let mut answer = self.browser.choose(place, text).await?;
        if answer.open {
            self.hand.press(&["escape".to_owned()]).await?;
            answer = self.browser.choose(place, text).await?;
        }
        ensure!(!answer.open, "liste açık kaldı, seçilemedi");
        let chosen = answer.chosen;
        Ok(Some(Done::Worked(format!(
            "“{what}” listesinden “{chosen}” seçildi"
        ))))
    }
}
