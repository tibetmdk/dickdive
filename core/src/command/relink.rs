//! Goes on after the connection to the model was lost.

use std::time::Duration;

use anyhow::{Error, Result, bail};
use tokio::time::Instant;

use super::live::connect;
use super::watch::Watch;

/// When it is lost again this soon after, trying further does not help.
const HOLDS: Duration = Duration::from_secs(3);

const GO_ON: &str = "Ekranın şimdiki hâli bu. Bağlantı koptu ve yeniden kuruldu, isteğin bir kısmı yapılmış olabilir. Görüntüye bak: olduysa finish'i çağır, olmadıysa kaldığın yerden devam et.";

impl Watch {
    /// Connects again and tells the new model what it was about. Fails with the
    /// reason for the loss when that does not help.
    pub(super) async fn relink(&mut self, reason: Error) -> Result<()> {
        let is_hopeless = self.relinked_at.is_some_and(|at| at.elapsed() < HOLDS);
        if is_quota(&reason) || is_hopeless {
            bail!(reason);
        }
        tracing::warn!("connecting again: {reason:#}");
        let Ok(link) = connect(self.doer.hand.clone()).await else {
            bail!(reason);
        };
        self.link = link;
        self.acquaint().await;
        self.relinked_at = Some(Instant::now());
        self.is_close = false;
        self.has_called = false;
        self.talk.take_said();
        self.queue.disown();
        // What is being done is reported to the new model when it is over.
        if !self.queue.is_running() && self.is_asked() {
            let so_far = self.queue.steps.so_far(&self.talk.request);
            self.ask(&format!("{so_far}\n{GO_ON}")).await;
        }
        Ok(())
    }

    /// Whether the model owes an answer to something.
    fn is_asked(&self) -> bool {
        self.microphone.is_none() || !self.talk.request.trim().is_empty()
    }
}

/// Whether the free allowance of the minute is used up.
pub fn is_quota(error: &Error) -> bool {
    format!("{error:#}").contains("quota")
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use super::*;

    #[test]
    fn tells_the_allowance_from_other_reasons() {
        let quota = anyhow!("You exceeded your current quota, please check your plan");
        assert!(is_quota(&quota.context("canlı bağlantı kurulamadı")));
        assert!(!is_quota(&anyhow!("canlı bağlantı koptu")));
    }
}
