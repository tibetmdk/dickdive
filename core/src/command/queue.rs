//! What the model wants done, one after the other.

use std::collections::VecDeque;

use anyhow::bail;
use futures_util::future::BoxFuture;
use tokio::time::Instant;

use super::doer::{Doer, Done};
use super::progress::Circles;
use super::scope::overreach;
use crate::live::{Call, Deed};
use crate::senses::Screen;

/// More than any sensible request takes.
const MAX_DEEDS: u32 = 40;

pub type Outcome = Result<Done, String>;

/// How it is put to the model.
pub fn told(outcome: &Outcome) -> Result<String, String> {
    match outcome {
        Ok(Done::Said(done)) => Ok(done.clone()),
        Ok(Done::Closeup { told, .. }) => Ok((*told).to_owned()),
        Err(reason) => Err(reason.clone()),
    }
}

#[derive(Default)]
pub struct Queue {
    waiting: VecDeque<Call>,
    running: Option<BoxFuture<'static, (Call, Outcome)>>,
    /// Done for the current request.
    count: u32,
    circles: Circles,
}

impl Queue {
    pub fn add(&mut self, call: Call) {
        self.waiting.push_back(call);
    }

    pub fn cancel(&mut self, ids: &[String]) {
        self.waiting.retain(|call| !ids.contains(&call.id));
    }

    /// Takes out everything that was not started.
    pub fn clear(&mut self) -> VecDeque<Call> {
        std::mem::take(&mut self.waiting)
    }

    /// The next deeds belong to a new request.
    pub fn start_over(&mut self) {
        self.count = 0;
        self.circles.start_over();
    }

    /// Whether anything was done for the current request.
    pub fn has_begun(&self) -> bool {
        self.count > 0
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn is_busy(&self) -> bool {
        self.is_running() || !self.waiting.is_empty()
    }

    /// Starts the next thing, unless something is going on. `asked_at` is when
    /// the model could begin to think about it.
    pub fn start_next(&mut self, doer: &Doer, screen: &Screen, request: &str, asked_at: Instant) {
        if self.is_running() {
            return;
        }
        let Some(call) = self.waiting.pop_front() else {
            return;
        };
        self.count += 1;
        tracing::info!(name = call.name, model = ?asked_at.elapsed(), "doing");
        let (doer, request) = (doer.clone(), request.to_owned());
        let settling = screen.settling();
        let is_too_much = self.count > MAX_DEEDS;
        let deed = Deed::read(&call);
        let refusal = deed.as_ref().ok().and_then(|deed| {
            overreach(deed, &request).or_else(|| self.circles.refuse(deed, &request))
        });
        self.running = Some(Box::pin(async move {
            let outcome = async {
                if is_too_much {
                    bail!("bu istek için çok fazla adım atıldı, finish ile bitir");
                }
                if let Some(reason) = refusal {
                    bail!(reason);
                }
                doer.perform(deed?, &request, settling).await
            };
            let outcome = outcome.await.map_err(|error| format!("{error:#}"));
            (call, outcome)
        }));
    }

    /// Waits for what is going on, forever when that is nothing.
    pub async fn finished(&mut self) -> (Call, Outcome) {
        let Some(running) = &mut self.running else {
            return std::future::pending().await;
        };
        let finished = running.await;
        self.running = None;
        finished
    }
}
