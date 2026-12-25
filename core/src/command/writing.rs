//! Makes sure that text only goes where it belongs.

use anyhow::{Result, bail, ensure};

use super::caution::Surroundings;
use super::doer::Doer;
use crate::live::Deed;

impl Doer {
    /// Fails when the text would be lost, or must not be written there.
    pub(super) fn may_write(&self, deed: &Deed, place: &Surroundings) -> Result<()> {
        let Deed::Type { field, .. } = deed else {
            return Ok(());
        };
        // The model is quick to try again before the first try can be seen.
        ensure!(
            self.previous.lock().unwrap().as_ref() != Some(deed),
            "bu zaten yazıldı, görüntüyü kontrol et"
        );
        ensure!(
            !place.front.class.is_empty(),
            "yazıyı alacak bir pencere yok, önce aç ya da tıkla"
        );
        ensure!(
            !place.wants_password(),
            "burası şifre alanı, kişi kendisi yazmalı"
        );
        if let Some(field) = field
            && place.takes_no_text()
        {
            bail!(
                "yazılmadı: “{field}” alanı seçilemedi. Üstünü bir şey örtüyor ya da yeri yanlış. Görüntüye bak, örteni kapat ya da sayfayı kaydır, sonra yeniden yaz"
            );
        }
        Ok(())
    }
}
