//! Lets the model answer a request and carries out what it asks for.

use std::time::Instant;

use anyhow::{Context, Result};
use tokio::sync::mpsc;

use super::risk::is_risky;
use super::run::Commander;
use crate::browser::{Element, Snapshot};
use crate::model::{Model, Prompt, Step};

/// A click the model wants but the person has to approve.
pub struct Pending {
    pub snapshot: Snapshot,
    pub element: Element,
}

impl Commander {
    pub(super) async fn converse(&self, request: &str) -> Result<String> {
        let model = self.model()?;
        // An old question must not be answered by a later “evet”.
        self.decline();
        let started = Instant::now();
        // Questions can still be answered when there is no readable page.
        let snapshot = self.browser.snapshot(true).await.ok();
        let prompt = Prompt::new(request, snapshot.as_ref());

        let (sender, steps) = mpsc::channel(16);
        let (_, answer) = tokio::try_join!(
            respond(model, &prompt, sender),
            self.follow(steps, snapshot, started),
        )?;
        Ok(answer)
    }

    /// Carries out steps as they arrive, without waiting for the full answer.
    async fn follow(
        &self,
        mut steps: mpsc::Receiver<Step>,
        snapshot: Option<Snapshot>,
        started: Instant,
    ) -> Result<String> {
        let mut answer = Answer::default();
        while let Some(step) = steps.recv().await {
            if answer.is_empty() {
                tracing::info!(elapsed = ?started.elapsed(), "first step");
            }
            match step {
                Step::Say(text) => answer.say(&text),
                Step::Highlight { reference, note } => {
                    let (snapshot, element) = pick(snapshot.as_ref(), reference)?;
                    self.overlay.highlight(snapshot.layout, element.rect, &note);
                    answer.add_line(&format!("{note} (“{}”)", element.name));
                }
                Step::Click { reference } => {
                    let (current, element) = pick(snapshot.as_ref(), reference)?;
                    let element = element.clone();
                    if is_risky(&element.name) {
                        self.overlay
                            .highlight(current.layout, element.rect, "Onayını bekliyor");
                        answer.add_line(&format!(
                            "“{}” için onayın gerekiyor. Tıklamam için “evet” yaz.",
                            element.name
                        ));
                        if let Some(snapshot) = snapshot {
                            self.ask_approval(Pending { snapshot, element });
                        }
                        // Nothing after an unapproved click may happen.
                        return Ok(answer.text);
                    }
                    self.press(current, &element).await?;
                    let elapsed = started.elapsed().as_millis();
                    answer.add_line(&format!("“{}” tıklandı ({elapsed} ms)", element.name));
                }
            }
            self.overlay.show_bubble(&answer.text);
        }
        if answer.is_empty() {
            answer.say("Buna bir cevap bulamadım.");
        }
        Ok(answer.text)
    }
}

async fn respond(model: &Model, prompt: &Prompt, steps: mpsc::Sender<Step>) -> Result<()> {
    let receiver_gone = steps.clone();
    tokio::select! {
        result = model.respond(prompt, steps) => result,
        // The follower stopped early, so the rest of the answer is not needed.
        () = receiver_gone.closed() => Ok(()),
    }
}

fn pick(snapshot: Option<&Snapshot>, reference: u64) -> Result<(&Snapshot, &Element)> {
    let snapshot = snapshot.context("açık sayfa okunamıyor")?;
    let element = snapshot
        .elements
        .iter()
        .find(|element| element.reference == reference)
        .context("model sayfada olmayan bir öğe seçti")?;
    Ok((snapshot, element))
}

#[derive(Default)]
struct Answer {
    text: String,
}

impl Answer {
    fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn say(&mut self, text: &str) {
        self.text.push_str(text);
    }

    fn add_line(&mut self, line: &str) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text.push_str(line);
    }
}
