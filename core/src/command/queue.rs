//! What the model wants done, one after the other.

use std::collections::VecDeque;

use anyhow::bail;
use futures_util::future::BoxFuture;
use tokio::time::Instant;

use super::circles::{Circles, MOVED_ON};
use super::closing;
use super::doer::{Doer, Done};
use super::enough::{is_enough, left_out};
use super::missed::is_in_vain;
use super::overreach::overreach;
use super::progress::Steps;
use super::sight::Sight;
use super::talk::Talk;
use crate::live::{Call, Deed};

/// More than any sensible request takes.
const MAX_DEEDS: u32 = 40;

pub type Outcome = Result<Done, String>;

/// How it is put to the model.
pub fn told(outcome: &Outcome) -> Result<String, String> {
    match outcome {
        Ok(Done::Said(done) | Done::Worked(done)) => Ok(done.clone()),
        Ok(Done::Closeup { told, .. }) => Ok((*told).to_owned()),
        Err(reason) => Err(reason.clone()),
    }
}

#[derive(Default)]
pub struct Queue {
    waiting: VecDeque<Call>,
    running: Option<BoxFuture<'static, (Call, Outcome)>>,
    /// What it was started for.
    underway: Option<Call>,
    /// Done for the current request.
    count: u32,
    circles: Circles,
    pub steps: Steps,
    /// Nothing has come of the last step.
    pub is_in_vain: bool,
    /// What is running was wanted by a model that is gone.
    is_disowned: bool,
    /// What is being done, even while the model still aims at it.
    current: Option<Call>,
    /// What was carried out for the current request.
    done: Vec<Call>,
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

    /// Drops everything, also what is going on. Returns whose answer is still due.
    pub fn halt(&mut self) -> Vec<Call> {
        self.running = None;
        self.is_disowned = false;
        self.current = None;
        let underway = self.underway.take();
        underway.into_iter().chain(self.clear()).collect()
    }

    /// Whoever wanted all this is gone. Only what is running goes on.
    pub fn disown(&mut self) {
        self.waiting.clear();
        self.is_disowned = self.is_running();
    }

    /// Whether what has just finished belonged to a model that is gone.
    pub fn take_disowned(&mut self) -> bool {
        std::mem::take(&mut self.is_disowned)
    }

    /// The next deeds belong to a new request.
    pub fn start_over(&mut self) {
        self.count = 0;
        self.circles.start_over();
        self.steps.start_over();
        self.done.clear();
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
    pub async fn start_next(&mut self, doer: &Doer, sight: &Sight, talk: &Talk, asked_at: Instant) {
        if self.is_running() {
            return;
        }
        let Some(call) = self.waiting.pop_front() else {
            return;
        };
        self.count += 1;
        tracing::info!(name = call.name, model = ?asked_at.elapsed(), "doing");
        let deeds = Deed::read_all(&call);
        let mut refusal = None;
        // Aiming goes on with the click before.
        if call.name != "aim" {
            self.circles.begin();
            self.current = Some(call.clone());
        }
        let is_writing = deeds.as_ref().is_ok_and(|deeds| deeds.len() > 1);
        for (at, deed) in deeds.iter().flatten().enumerate() {
            if at == 0 && is_writing {
                self.circles.goes_into(deed);
            } else if refusal.is_none() {
                refusal = self.object_to(deed, doer, sight, talk).await;
            }
        }
        self.underway = Some(call.clone());
        let (doer, request) = (doer.clone(), talk.request.clone());
        let view = sight.screen.view();
        self.running = Some(Box::pin(async move {
            let outcome = async {
                if let Some(reason) = refusal {
                    bail!(reason);
                }
                let deeds = deeds?;
                if let Some(chosen) = doer.choose(&deeds).await? {
                    return Ok(chosen);
                }
                let mut done = Done::Said(String::new());
                for deed in deeds {
                    done = doer.clone().perform(deed, &request, &view).await?;
                    // The rest has to wait until the model has looked.
                    if done.text().is_none() {
                        break;
                    }
                }
                Ok(done)
            };
            let outcome = outcome.await.map_err(|error| format!("{error:#}"));
            (call, outcome)
        }));
    }

    /// Remembers what a call has come to. After a closeup it still goes on.
    pub fn take_in(&mut self, call: &Call, outcome: &Outcome) {
        self.is_in_vain = told(outcome).is_ok_and(|told| is_in_vain(&told));
        match outcome {
            Ok(Done::Closeup { .. }) => return,
            Ok(_) => {
                self.circles.done();
                self.done.extend(self.current.take());
            }
            Err(_) => {}
        }
        self.steps.add(call, outcome);
    }

    /// Returns why something is better left undone.
    async fn object_to(
        &mut self,
        deed: &Deed,
        doer: &Doer,
        sight: &Sight,
        talk: &Talk,
    ) -> Option<String> {
        if self.count > MAX_DEEDS {
            return Some("bu istek için çok fazla adım atıldı, finish ile bitir".to_owned());
        }
        let request = &talk.request;
        let earlier = talk.earlier_request();
        if let Some(reason) = overreach(deed, request, earlier.as_deref()) {
            return Some(reason);
        }
        if let Some(reason) = closing::object(deed) {
            return Some(reason.to_owned());
        }
        if let Some(reason) = doer.object_to_leaving(deed, request) {
            return Some(reason);
        }
        let may_repeat = talk.wants_repetition();
        if self.circles.is_again(deed, may_repeat)
            && doer.has_moved_on(sight.asked(), &sight.screen).await
        {
            return Some(MOVED_ON.to_owned());
        }
        if !may_repeat && let Some(reason) = doer.opened.lock().unwrap().object(deed) {
            return Some(reason.to_owned());
        }
        let refusal = self.circles.refuse(deed, request, may_repeat);
        refusal.map(str::to_owned)
    }

    /// Whether the last step has finished a request, as far as the model and we can
    /// tell.
    pub fn has_done_all(&self, request: &str) -> bool {
        let is_last = |call: &Call| call.args["last"].as_bool() == Some(true);
        !self.is_busy() && self.done.last().is_some_and(is_last) && is_enough(request, &self.done)
    }

    /// What a request ends with, when no step had to do with that.
    pub fn left_out(&self, request: &str) -> Option<String> {
        left_out(request, &self.done)
    }

    /// Waits for what is going on, forever when that is nothing.
    pub async fn finished(&mut self) -> (Call, Outcome) {
        let Some(running) = &mut self.running else {
            return std::future::pending().await;
        };
        let finished = running.await;
        self.running = None;
        self.underway = None;
        finished
    }
}
