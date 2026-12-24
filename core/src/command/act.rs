//! Carries out a single action and says what was done.

use anyhow::{Context, Result};

use super::run::Commander;
use crate::browser::{Element, Rect, Snapshot};
use crate::model::Action;

impl Commander {
    pub(super) async fn act(&self, action: &Action, snapshot: Option<&Snapshot>) -> Result<String> {
        match action {
            Action::Click { reference } => {
                let (snapshot, element) = pick(snapshot, *reference)?;
                self.point_at(snapshot, element).await?;
                self.browser.click(&snapshot.page, *reference).await?;
                Ok(format!("“{}” tıklandı", element.name))
            }
            Action::Highlight { reference, note } => {
                let (snapshot, element) = pick(snapshot, *reference)?;
                self.highlight(snapshot, element, note).await?;
                Ok(format!("{note} (“{}”)", element.name))
            }
            Action::Type {
                reference,
                text,
                submit,
            } => {
                let (snapshot, element) = pick(snapshot, *reference)?;
                self.point_at(snapshot, element).await?;
                self.browser
                    .type_text(&snapshot.page, *reference, text, *submit)
                    .await?;
                let entered = if *submit {
                    "yazılıp Enter'a basıldı"
                } else {
                    "yazıldı"
                };
                Ok(format!("“{}” kutusuna “{text}” {entered}", element.name))
            }
            Action::Open { address } => {
                self.browser.open(address).await?;
                Ok(format!("{address} açıldı"))
            }
            Action::Scroll { down } => {
                self.browser.scroll(*down).await?;
                Ok(format!(
                    "Sayfa {} kaydırıldı",
                    if *down { "aşağı" } else { "yukarı" }
                ))
            }
            Action::Back => {
                self.browser.go_back().await?;
                Ok("Önceki sayfaya dönüldü".to_owned())
            }
        }
    }

    pub(super) async fn highlight(
        &self,
        snapshot: &Snapshot,
        element: &Element,
        note: &str,
    ) -> Result<()> {
        let rect = self.on_screen(snapshot, element).await?;
        self.overlay.highlight(snapshot.layout, rect, note);
        Ok(())
    }

    /// Sends the cursor to an element. Nothing waits for it to get there.
    pub(super) async fn point_at(&self, snapshot: &Snapshot, element: &Element) -> Result<()> {
        let rect = self.on_screen(snapshot, element).await?;
        self.overlay.point_at(snapshot.layout, rect);
        Ok(())
    }

    async fn on_screen(&self, snapshot: &Snapshot, element: &Element) -> Result<Rect> {
        if element.offscreen {
            self.browser.reveal(&snapshot.page, element.reference).await
        } else {
            Ok(element.rect)
        }
    }
}

pub fn pick(snapshot: Option<&Snapshot>, reference: u64) -> Result<(&Snapshot, &Element)> {
    let snapshot = snapshot.context("açık sayfa okunamıyor")?;
    let element = snapshot
        .elements
        .iter()
        .find(|element| element.reference == reference)
        .context("model sayfada olmayan bir öğe seçti")?;
    Ok((snapshot, element))
}
