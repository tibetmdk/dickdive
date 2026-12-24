//! Works on a request together with the model: act, look at the result, go on.

use anyhow::{Context, Result, anyhow};
use tokio::sync::mpsc;

use super::act::pick;
use super::risk;
use super::run::Commander;
use super::task::Task;
use crate::browser::Snapshot;
use crate::model::{Action, Effort, Prompt, Situation, Step};

/// An action the person has to approve, and the task that waits for it.
pub struct Pending {
    task: Task,
    snapshot: Option<Snapshot>,
    action: Action,
    last: bool,
}

/// How a round with the model ended.
enum Outcome {
    Continue,
    /// The last action completed the request.
    Achieved,
    /// The model answered in words.
    Said(String),
    /// The person has to answer this first.
    Asked(String),
}

impl Commander {
    pub(super) async fn converse(&self, request: &str) -> Result<String> {
        // An old question must not be answered by a later “evet”.
        self.decline();
        self.pursue(Task::new(request)).await
    }

    /// Carries out the approved action and goes on with its task.
    pub(super) async fn approve(&self) -> Result<String> {
        let pending = self.pending.lock().unwrap().take();
        let Pending {
            mut task,
            snapshot,
            action,
            last,
        } = pending.context("onay bekleyen bir işlem yok")?;
        let done = self.act(&action, snapshot.as_ref()).await?;
        task.advance(&action, done);
        if last {
            self.remember(&task, String::new());
            return Ok(task.report());
        }
        let _ = self.browser.settle().await;
        self.pursue(task).await
    }

    async fn pursue(&self, mut task: Task) -> Result<String> {
        let _busy = self.overlay.busy();
        tokio::select! {
            answer = self.work(&mut task) => answer,
            () = self.stop_requested() => Ok("Durdum.".to_owned()),
        }
    }

    async fn work(&self, task: &mut Task) -> Result<String> {
        loop {
            let effort = task.next_turn()?;
            tracing::info!(?effort, elapsed = ?task.elapsed(), "asking the model");
            // Questions can still be answered when there is no readable page.
            let snapshot = self.browser.snapshot(true).await.ok();
            match self.take_turn(task, effort, snapshot.as_ref()).await? {
                Outcome::Continue => {
                    let _ = self.browser.settle().await;
                }
                Outcome::Achieved => {
                    self.remember(task, String::new());
                    return Ok(task.report());
                }
                Outcome::Said(answer) => {
                    self.remember(task, answer.clone());
                    return Ok(answer);
                }
                Outcome::Asked(question) => return Ok(question),
            }
        }
    }

    async fn take_turn(
        &self,
        task: &mut Task,
        effort: Effort,
        snapshot: Option<&Snapshot>,
    ) -> Result<Outcome> {
        let prompt = Prompt::new(&Situation {
            request: &task.request,
            progress: &task.log,
            history: &self.memory.lock().unwrap().recall(),
            snapshot,
        });
        let (sender, steps) = mpsc::channel(16);
        let ((), outcome) = tokio::try_join!(
            self.listen(&prompt, effort, sender),
            self.follow(task, steps, snapshot),
        )?;
        Ok(outcome)
    }

    async fn listen(
        &self,
        prompt: &Prompt,
        effort: Effort,
        steps: mpsc::Sender<Step>,
    ) -> Result<()> {
        let follower = steps.clone();
        tokio::select! {
            result = self.model()?.respond(prompt, effort, steps) => result,
            // The follower has what it needs, so the rest is not waited for.
            () = follower.closed() => Ok(()),
        }
    }

    /// Carries out steps as they arrive, without waiting for the full answer.
    async fn follow(
        &self,
        task: &mut Task,
        mut steps: mpsc::Receiver<Step>,
        snapshot: Option<&Snapshot>,
    ) -> Result<Outcome> {
        let mut said = String::new();
        let mut acted = false;
        while let Some(step) = steps.recv().await {
            match step {
                Step::Say(text) => {
                    said.push_str(&text);
                    self.overlay.show_bubble(&said);
                }
                Step::Act { action, last } => {
                    acted = true;
                    if let Some(outcome) = self.carry_out(task, action, last, snapshot).await? {
                        return Ok(outcome);
                    }
                }
            }
        }
        if acted {
            return Ok(Outcome::Continue);
        }
        // Now and then the model writes down an address instead of opening it.
        if let Some(address) = lone_address(&said) {
            let action = Action::Open { address };
            let outcome = self.carry_out(task, action, false, snapshot).await?;
            return Ok(outcome.unwrap_or(Outcome::Continue));
        }
        if is_written_call(&said) {
            task.stumble(anyhow!("işlemi yazıya döktün, aracı gerçekten çağır"))?;
            return Ok(Outcome::Continue);
        }
        if said.is_empty() {
            said.push_str("Buna bir cevap bulamadım.");
        }
        Ok(Outcome::Said(said))
    }

    /// Does one thing. Returns an outcome when the turn ends with it.
    async fn carry_out(
        &self,
        task: &mut Task,
        action: Action,
        last: bool,
        snapshot: Option<&Snapshot>,
    ) -> Result<Option<Outcome>> {
        let action = task.reconsider(action);
        if let Some(question) = self.needs_approval(&action, snapshot).await? {
            *self.pending.lock().unwrap() = Some(Pending {
                task: task.clone(),
                snapshot: snapshot.cloned(),
                action,
                last,
            });
            return Ok(Some(Outcome::Asked(question)));
        }
        match self.act(&action, snapshot).await {
            Ok(done) => {
                self.overlay.show_bubble(&done);
                task.advance(&action, done);
            }
            Err(error) => {
                tracing::warn!("step failed: {error:#}");
                task.stumble(error)?;
                return Ok(Some(Outcome::Continue));
            }
        }
        // Opening a menu is rarely all that was wanted, whatever the model says.
        let is_done = last && !opens_menu(&action, snapshot);
        Ok(match is_done {
            true => Some(Outcome::Achieved),
            false => action.changes_page().then_some(Outcome::Continue),
        })
    }

    async fn needs_approval(
        &self,
        action: &Action,
        snapshot: Option<&Snapshot>,
    ) -> Result<Option<String>> {
        let target = match action.target().map(|reference| pick(snapshot, reference)) {
            Some(Ok(target)) => Some(target),
            // Not there: carrying it out will fail and tell the model why.
            Some(Err(_)) => return Ok(None),
            None => None,
        };
        let Some(question) = risk::question(action, target.map(|(_, element)| element)) else {
            return Ok(None);
        };
        if let Some((snapshot, element)) = target {
            self.highlight(snapshot, element, "Onayını bekliyor")
                .await?;
        }
        Ok(Some(format!("{question} “evet” ya da “hayır” yaz.")))
    }

    fn remember(&self, task: &Task, said: String) {
        self.memory.lock().unwrap().add(task.remember(said));
    }
}

fn opens_menu(action: &Action, snapshot: Option<&Snapshot>) -> bool {
    let Action::Click { reference } = action else {
        return false;
    };
    pick(snapshot, *reference).is_ok_and(|(_, element)| element.opens)
}

/// Whether the model wrote something like `open(url="…")` as its answer.
fn is_written_call(text: &str) -> bool {
    text.split_once('(').is_some_and(|(name, arguments)| {
        name.trim()
            .chars()
            .all(|letter| letter.is_ascii_lowercase())
            && arguments.contains("remaining")
    })
}

/// The address, when a text consists of nothing else.
fn lone_address(text: &str) -> Option<String> {
    let text = text.trim();
    let is_address = text.starts_with("https://") && !text.contains(char::is_whitespace);
    is_address.then(|| text.to_owned())
}
