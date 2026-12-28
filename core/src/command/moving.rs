//! Takes windows to another screen. Left to key combinations, the model once
//! moved the window that it saw instead of the one that was meant.

use anyhow::{Context, Result, ensure};

use super::desk::{call, on_side};
use super::doer::Doer;
use crate::live::Side;

impl Doer {
    pub(super) async fn move_app(&self, name: &str, to: Side) -> Result<String> {
        let screens = self.hand.screens().await?;
        ensure!(screens.len() > 1, "taşınacak başka ekran yok");
        // The next from where the window is, which only the desktop knows.
        let target = match to {
            Side::Other => "",
            to => &on_side(to, &screens, "").context("ekran bulunamadı")?.name,
        };
        let moved = self.hand.move_app(name, target).await?;
        let there = self.hand.work_screen().await?;
        Ok(format!("{moved} taşındı: {}", call(&there, &screens)))
    }
}
