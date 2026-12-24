//! Actions that wait for the person's word.

use anyhow::{Context, Result};

use super::act::pick;
use super::reply::Reply;
use super::risk;
use super::run::Commander;
use super::task::Task;
use crate::browser::Snapshot;
use crate::model::Action;

const WAITING: &str = "Onayını bekliyor";

/// An action the person has to approve, and the task that waits for it.
pub struct Pending {
    pub task: Task,
    pub snapshot: Option<Snapshot>,
    pub action: Action,
    pub last: bool,
}

impl Commander {
    /// Carries out the approved action and goes on with its task.
    pub(super) async fn approve(&self) -> Result<Reply> {
        let pending = self.pending.lock().unwrap().take();
        let Pending {
            mut task,
            snapshot,
            action,
            last,
        } = pending.context("onay bekleyen bir işlem yok")?;
        self.overlay.clear_highlight();
        let done = self.act(&action, snapshot.as_ref()).await?;
        task.advance(&action, done);
        if last {
            self.remember(&task, String::new());
            return Ok(task.report().into());
        }
        let _ = self.browser.settle().await;
        self.pursue(task).await
    }

    pub(super) fn decline(&self) -> String {
        if self.pending.lock().unwrap().take().is_some() {
            self.overlay.clear_highlight();
        }
        "Tamam, yapmıyorum.".to_owned()
    }

    /// Returns the question to ask first, if the action needs one.
    pub(super) async fn needs_approval(
        &self,
        action: &Action,
        snapshot: Option<&Snapshot>,
    ) -> Result<Option<String>> {
        let question = match action {
            Action::ClickAt { place, what } => {
                let snapshot = snapshot.context("açık sayfa okunamıyor")?;
                let found = self.browser.inspect(&snapshot.page, *place).await?;
                let question = risk::question_at(what, found.name.as_deref());
                if question.is_some() {
                    self.overlay.highlight(snapshot.layout, found.rect, WAITING);
                }
                question
            }
            _ => {
                let target = match action.target().map(|reference| pick(snapshot, reference)) {
                    Some(Ok(target)) => Some(target),
                    // Not there: carrying it out will fail and tell the model why.
                    Some(Err(_)) => return Ok(None),
                    None => None,
                };
                let question = risk::question(action, target.map(|(_, element)| element));
                if let (Some(_), Some((snapshot, element))) = (&question, target) {
                    self.highlight(snapshot, element, WAITING).await?;
                }
                question
            }
        };
        Ok(question)
    }
}
