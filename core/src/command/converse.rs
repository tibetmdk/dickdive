//! Works on a request together with the model: act, look at the result, go on.

use anyhow::{Result, anyhow};
use tokio::sync::mpsc;

use super::act::pick;
use super::approval::Pending;
use super::reply::Reply;
use super::run::Commander;
use super::task::Task;
use crate::browser::{Screenshot, Snapshot};
use crate::model::{Action, Effort, Prompt, Situation, Step, is_blank};
use crate::shell::Bubble;

/// How often an empty page is waited for.
const MAX_WAITS: u32 = 4;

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
    pub(super) async fn converse(&self, request: &str) -> Result<Reply> {
        // An old question must not be answered by a later “evet”.
        self.decline();
        self.pursue(Task::new(request)).await
    }

    pub(super) async fn pursue(&self, mut task: Task) -> Result<Reply> {
        let _busy = self.overlay.busy();
        tokio::select! {
            answer = self.work(&mut task) => answer,
            () = self.stop_requested() => Ok("Durdum.".to_owned().into()),
        }
    }

    async fn work(&self, task: &mut Task) -> Result<Reply> {
        loop {
            let effort = task.next_turn()?;
            tracing::info!(?effort, elapsed = ?task.elapsed(), "asking the model");
            // Questions can still be answered when there is no readable page.
            let snapshot = self.read_page(task).await;
            match self.take_turn(task, effort, snapshot.as_ref()).await? {
                // Nothing on the page has changed, so there is nothing to wait for.
                Outcome::Continue if task.wants_look() => {}
                Outcome::Continue => {
                    let _ = self.browser.settle().await;
                }
                Outcome::Achieved => {
                    self.remember(task, String::new());
                    return Ok(task.report().into());
                }
                Outcome::Said(answer) => {
                    self.remember(task, answer.clone());
                    return Ok(answer.into());
                }
                Outcome::Asked(question) => return Ok(Reply::Question(question)),
            }
        }
    }

    /// Reads the page, after giving one that is still empty time to load: asking
    /// the model about nothing takes longer than waiting.
    async fn read_page(&self, task: &Task) -> Option<Snapshot> {
        let mut snapshot = self.browser.snapshot(true).await.ok();
        if task.log.is_empty() {
            return snapshot;
        }
        for _ in 0..MAX_WAITS {
            if !snapshot.as_ref().is_some_and(is_blank) {
                break;
            }
            let _ = self.browser.settle().await;
            snapshot = self.browser.snapshot(true).await.ok();
        }
        snapshot
    }

    async fn take_turn(
        &self,
        task: &mut Task,
        effort: Effort,
        snapshot: Option<&Snapshot>,
    ) -> Result<Outcome> {
        task.observe(snapshot);
        let screenshot = match task.take_look() {
            true => self.look(task).await,
            false => None,
        };
        let prompt = Prompt::new(Situation {
            request: &task.request,
            progress: &task.log,
            history: &self.memory.lock().unwrap().recall(),
            snapshot,
            screenshot,
        });
        let (sender, steps) = mpsc::channel(16);
        let ((), outcome) = tokio::try_join!(
            self.consult(&prompt, effort, sender),
            self.follow(task, steps, snapshot),
        )?;
        Ok(outcome)
    }

    /// Takes a screenshot, or tells the model why there is none.
    async fn look(&self, task: &mut Task) -> Option<Screenshot> {
        match self.browser.screenshot().await {
            Ok(screenshot) => Some(screenshot),
            Err(error) => {
                task.log.push(format!("Görüntü alınamadı: {error:#}"));
                None
            }
        }
    }

    async fn consult(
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
        let mut is_first = true;
        while let Some(step) = steps.recv().await {
            match step {
                Step::Say(text) => {
                    said.push_str(&text);
                    self.overlay.show(Bubble::Answer(said.clone()));
                }
                Step::Act { action, last } => {
                    acted = true;
                    // Only across turns: within one, "press it twice" is meant.
                    if std::mem::take(&mut is_first) && task.is_repeat(&action) {
                        return Ok(settle_repeat(task, &action, snapshot));
                    }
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
        if task.log.is_empty() && said.trim() == "Tamam." {
            task.stumble(anyhow!("henüz hiçbir şey yapmadın, isteği yerine getir"))?;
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
                tracing::info!("{done}");
                self.overlay.show(Bubble::Working(done.clone()));
                task.advance(&action, done);
            }
            Err(error) => {
                tracing::warn!("step failed: {error:#}");
                task.stumble(error)?;
                return Ok(Some(Outcome::Continue));
            }
        }
        // Opening a menu is rarely all that was wanted, whatever the model says.
        let is_done = last && !opens_menu(&action, snapshot) && action != Action::Look;
        if is_done && task.is_single_step() {
            self.learn(&task.request, &action, snapshot);
        }
        Ok(match is_done {
            true => Some(Outcome::Achieved),
            false => action.changes_page().then_some(Outcome::Continue),
        })
    }

    pub(super) fn remember(&self, task: &Task, said: String) {
        self.memory.lock().unwrap().add(task.remember(said));
    }
}

/// Decides what to make of an action that already had no effect once: a page or
/// a menu may still be loading, anything else is as done as it will get.
fn settle_repeat(task: &mut Task, action: &Action, snapshot: Option<&Snapshot>) -> Outcome {
    if matches!(action, Action::Open { .. }) || opens_menu(action, snapshot) {
        task.advance(&Action::Wait, "Sayfa bekleniyor".to_owned());
        Outcome::Continue
    } else {
        Outcome::Achieved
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
