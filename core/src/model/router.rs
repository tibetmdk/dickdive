//! Chooses who answers: Gemini is quick, Codex is clever.

use std::time::Duration;

use anyhow::{Result, anyhow};
use futures_util::StreamExt;
use tokio::sync::mpsc;

use super::codex::Codex;
use super::gemini::Gemini;
use super::provider::{Refusal, Steps, first_answer};
use super::{Effort, Prompt, Step};

/// Codex takes about two seconds itself, so it is asked late.
const PATIENCE_WITH_GEMINI: Duration = Duration::from_millis(2500);
const PATIENCE_WITH_CODEX: Duration = Duration::from_secs(8);

#[derive(Clone)]
pub struct Model {
    gemini: Option<Gemini>,
    codex: Option<Codex>,
}

impl Model {
    /// Uses whatever the person has set up. One of the two is enough.
    pub fn new() -> Result<Self> {
        let codex = Codex::find();
        let gemini = match Gemini::new() {
            Ok(gemini) => Some(gemini),
            Err(error) if codex.is_none() => return Err(error),
            Err(error) => {
                tracing::warn!("no Gemini: {error:#}");
                None
            }
        };
        Ok(Self { gemini, codex })
    }

    /// Opens connections early, so the first request does not wait for them.
    pub async fn warm_up(&self) {
        tokio::join!(
            async {
                if let Some(gemini) = &self.gemini {
                    gemini.warm_up().await;
                }
            },
            async {
                if let Some(codex) = &self.codex {
                    codex.warm_up().await;
                }
            },
        );
    }

    /// Sends the prompt and passes on each step the moment it arrives.
    pub async fn respond(
        &self,
        prompt: &Prompt,
        effort: Effort,
        steps: mpsc::Sender<Step>,
    ) -> Result<()> {
        let answer = self.start(prompt, effort).await;
        let mut answer = answer.map_err(|refusal| refusal.reason)?;
        while let Some(step) = answer.next().await {
            steps.send(step?).await?;
        }
        Ok(())
    }

    async fn start(&self, prompt: &Prompt, effort: Effort) -> Result<Steps, Refusal> {
        match (&self.gemini, &self.codex) {
            (Some(gemini), Some(codex)) => {
                let quick = gemini.start(prompt, effort);
                let clever = codex.start(prompt);
                match effort {
                    Effort::Quick => first_answer(quick, clever, PATIENCE_WITH_GEMINI).await,
                    Effort::Careful => first_answer(clever, quick, PATIENCE_WITH_CODEX).await,
                }
            }
            (Some(gemini), None) => gemini.start(prompt, effort).await,
            (None, Some(codex)) => codex.start(prompt).await,
            (None, None) => Err(Refusal::temporary(anyhow!("model yok"))),
        }
    }
}
