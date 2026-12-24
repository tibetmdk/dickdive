//! Takes requests and dictation by voice.

use anyhow::{Result, bail};

use super::run::Commander;
use crate::shell::Bubble;
use crate::voice::Heard;

/// What to do with the words.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Purpose {
    /// Carry them out.
    Request,
    /// Type them into the application in front.
    Dictation,
}

impl Commander {
    /// Listens to a sentence, or ends the one being spoken.
    pub async fn listen(&self, purpose: Purpose) {
        let speaking = self.speaking.lock().unwrap().take();
        if speaking.is_some_and(|finish| finish.now()) {
            return;
        }
        self.prepare();
        match self.hear().await {
            Ok(Some(words)) if purpose == Purpose::Dictation => {
                self.overlay.insert_text(&words);
                self.overlay.hide_bubble();
            }
            Ok(Some(words)) => {
                self.execute(&words).await;
            }
            Ok(None) => self.overlay.hide_bubble(),
            Err(error) => {
                tracing::warn!("cannot listen: {error:#}");
                self.overlay
                    .show(Bubble::Answer(format!("Dinleyemedim: {error:#}")));
            }
        }
    }

    /// Returns nothing when nobody spoke or listening was stopped.
    async fn hear(&self) -> Result<Option<String>> {
        let mut listening = self.voice.listen().await?;
        *self.speaking.lock().unwrap() = Some(listening.finisher()?);
        let _busy = self.overlay.busy();
        let mut words = String::new();
        let mut level = 0.0;
        let heard = loop {
            self.overlay.show(Bubble::Listening {
                words: words.clone(),
                level,
            });
            let heard = tokio::select! {
                heard = listening.next() => heard?,
                () = self.stop_requested() => break None,
            };
            match heard {
                Heard::Level(loudness) => level = loudness,
                Heard::Partial(text) => words = text,
                Heard::Final(text) => break Some(text),
                Heard::Nothing => break None,
                Heard::Failed(reason) => bail!(reason),
            }
        };
        self.speaking.lock().unwrap().take();
        Ok(heard)
    }
}
