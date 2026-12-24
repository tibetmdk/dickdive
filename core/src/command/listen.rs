//! Takes requests and dictation by voice.

use anyhow::{Result, bail};

use super::reply::Reply;
use super::run::Commander;
use super::watch::tell;
use crate::settings;
use crate::shell::Bubble;
use crate::voice::{Heard, Listening};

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
        if purpose == Purpose::Request && settings::uses_live() {
            if self.live.is_conversing() {
                return self.stop();
            }
            match self.converse_aloud().await {
                Ok(()) => return,
                Err(error) => tracing::warn!("cannot converse: {error:#}"),
            }
        }
        self.prepare();
        match self.hear("").await {
            Ok(Some(words)) if purpose == Purpose::Dictation => {
                self.overlay.insert_text(&words);
                self.overlay.hide_bubble();
            }
            Ok(Some(words)) => {
                let mut reply = self.execute(&words).await;
                // Asked aloud, so the answer may be given aloud as well.
                while let Reply::Question(question) = &reply {
                    let Ok(Some(words)) = self.hear(question).await else {
                        self.overlay.show(reply.into_bubble());
                        return;
                    };
                    reply = self.execute(&words).await;
                }
            }
            Ok(None) => self.overlay.hide_bubble(),
            Err(error) => {
                tracing::warn!("cannot listen: {error:#}");
                self.overlay
                    .show(Bubble::Answer(format!("Dinleyemedim: {error:#}")));
            }
        }
    }

    /// Shows `question` until somebody speaks. Returns nothing when nobody does,
    /// or when listening is stopped.
    async fn hear(&self, question: &str) -> Result<Option<String>> {
        let mut listening = self.voice.listen().await?;
        *self.speaking.lock().unwrap() = Some(listening.finisher()?);
        let _busy = self.overlay.busy();
        tell(&self.browser, "media.hush");
        let heard = self.follow_speech(&mut listening, question).await;
        tell(&self.browser, "media.unhush");
        self.speaking.lock().unwrap().take();
        heard
    }

    /// Shows the words while they are spoken.
    async fn follow_speech(
        &self,
        listening: &mut Listening,
        question: &str,
    ) -> Result<Option<String>> {
        let mut words = question.to_owned();
        let mut level = 0.0;
        loop {
            self.overlay.show(Bubble::Listening {
                words: words.clone(),
                level,
            });
            let heard = tokio::select! {
                heard = listening.next() => heard?,
                () = self.stop_requested() => return Ok(None),
            };
            match heard {
                Heard::Level(loudness) => level = loudness,
                Heard::Partial(text) => words = text,
                Heard::Final(text) => return Ok(Some(text)),
                Heard::Nothing => return Ok(None),
                Heard::Failed(reason) => bail!(reason),
            }
        }
    }
}
