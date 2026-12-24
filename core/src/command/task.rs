//! A request the model is working on, and what is remembered afterwards.

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};

use super::eyes::needs_eyes;
use crate::browser::{Snapshot, Stale};
use crate::model::{Action, Effort, Exchange};

const MAX_TURNS: u32 = 12;
const MAX_FAILURES: u32 = 3;
/// Tasks still going after this many turns are not simple.
const QUICK_TURNS: u32 = 6;
const REMEMBERED: usize = 4;

#[derive(Debug, Clone)]
pub struct Task {
    pub request: String,
    /// Everything that happened, for the model: also what went wrong.
    pub log: Vec<String>,
    /// What was achieved, for the person.
    done: Vec<String>,
    /// The latest action, and the page it was done on.
    latest: Option<(Action, Option<u64>)>,
    page: Option<u64>,
    wants_look: bool,
    turns: u32,
    failures: u32,
    stumbled: bool,
    started: Instant,
}

impl Task {
    pub fn new(request: &str) -> Self {
        Self {
            request: request.to_owned(),
            log: Vec::new(),
            done: Vec::new(),
            latest: None,
            page: None,
            wants_look: needs_eyes(request),
            turns: 0,
            failures: 0,
            stumbled: false,
            started: Instant::now(),
        }
    }

    /// Starts another round with the model and says how hard it should think.
    pub fn next_turn(&mut self) -> Result<Effort> {
        if self.turns == MAX_TURNS {
            bail!("iş çok uzadı, burada bıraktım");
        }
        self.turns += 1;
        let is_hard = std::mem::take(&mut self.stumbled) || self.turns > QUICK_TURNS;
        Ok(if is_hard {
            Effort::Careful
        } else {
            Effort::Quick
        })
    }

    /// Takes note of the page at the start of a turn.
    pub fn observe(&mut self, snapshot: Option<&Snapshot>) {
        self.page = snapshot.map(fingerprint);
    }

    /// Whether this was the latest thing done, and to no effect. The model does
    /// not always see that its work is finished, or that a page is still loading.
    pub fn is_repeat(&self, action: &Action) -> bool {
        self.latest.as_ref().is_some_and(|(latest, page)| {
            // Opening an address again starts the loading over, so it never helps.
            latest == action && (matches!(action, Action::Open { .. }) || *page == self.page)
        })
    }

    /// Whether everything so far took one action, without any detour.
    pub fn is_single_step(&self) -> bool {
        self.log.len() == 1 && self.done.len() == 1
    }

    /// Whether the model asked to see the page.
    pub fn wants_look(&self) -> bool {
        self.wants_look
    }

    /// Like `wants_look`, but only true once per request to see the page.
    pub fn take_look(&mut self) -> bool {
        std::mem::take(&mut self.wants_look)
    }

    /// Notes a step that worked.
    pub fn advance(&mut self, action: &Action, result: String) {
        self.wants_look = *action == Action::Look;
        if !matches!(action, Action::Wait | Action::Look) {
            self.latest = Some((action.clone(), self.page));
            self.done.push(result.clone());
        }
        // Told plainly, or the model may open and close the same menu forever.
        let note = if self.log.contains(&result) {
            format!("{result} (yine aynı işlem; işe yaramıyorsa başka bir yol dene)")
        } else {
            result
        };
        self.log.push(note);
    }

    /// Notes a failed step, so the model can try another way.
    pub fn stumble(&mut self, error: anyhow::Error) -> Result<()> {
        if error.is::<Stale>() {
            return Ok(());
        }
        self.failures += 1;
        if self.failures == MAX_FAILURES {
            return Err(error);
        }
        self.stumbled = true;
        self.log.push(format!("Başarısız: {error:#}"));
        Ok(())
    }

    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }

    /// Turns the finished task into a memory.
    pub fn remember(&self, said: String) -> Exchange {
        Exchange {
            request: self.request.clone(),
            done: self.done.clone(),
            said,
        }
    }

    /// What was done, with the time it took.
    pub fn report(&self) -> String {
        let elapsed = self.elapsed().as_millis();
        let time = if elapsed < 1000 {
            format!("{elapsed} ms")
        } else {
            format!("{:.1} sn", elapsed as f64 / 1000.0).replace('.', ",")
        };
        format!(
            "{} ({time})",
            self.done.join(
                "
"
            )
        )
    }
}

/// A number that changes when the page does.
fn fingerprint(snapshot: &Snapshot) -> u64 {
    let mut hasher = DefaultHasher::new();
    (&snapshot.page.id, &snapshot.page.url, &snapshot.text).hash(&mut hasher);
    for element in &snapshot.elements {
        (element.reference, &element.name).hash(&mut hasher);
    }
    hasher.finish()
}

/// The last few exchanges, kept only while the assistant runs.
#[derive(Default)]
pub struct Memory(VecDeque<Exchange>);

impl Memory {
    pub fn add(&mut self, exchange: Exchange) {
        if self.0.len() == REMEMBERED {
            self.0.pop_front();
        }
        self.0.push_back(exchange);
    }

    pub fn recall(&self) -> Vec<Exchange> {
        self.0.iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn thinks_harder_after_a_mistake_and_in_long_tasks() {
        let mut task = Task::new("ara");
        assert_eq!(task.next_turn().unwrap(), Effort::Quick);
        task.stumble(anyhow!("olmadı")).unwrap();
        assert_eq!(task.next_turn().unwrap(), Effort::Careful);
        for _ in 2..QUICK_TURNS {
            assert_eq!(task.next_turn().unwrap(), Effort::Quick);
        }
        assert_eq!(task.next_turn().unwrap(), Effort::Careful);
    }

    #[test]
    fn notices_when_an_action_is_repeated_to_no_effect() {
        let click = Action::Click { reference: 1 };
        let open = Action::Open {
            address: "https://a.com".into(),
        };
        let mut task = Task::new("aç");
        task.page = Some(1);
        assert!(!task.is_repeat(&click));

        task.advance(&click, "tıklandı".into());
        task.advance(&Action::Wait, "bekleniyor".into());
        assert!(task.is_repeat(&click));
        assert!(!task.is_repeat(&Action::Click { reference: 2 }));
        task.page = Some(2);
        assert!(!task.is_repeat(&click));

        task.advance(&open, "açıldı".into());
        task.page = Some(3);
        assert!(task.is_repeat(&open));
    }

    #[test]
    fn gives_up_eventually() {
        let mut task = Task::new("ara");
        for _ in 0..MAX_TURNS {
            task.next_turn().unwrap();
        }
        assert!(task.next_turn().is_err());
        assert!(task.stumble(anyhow!("1")).is_ok());
        assert!(task.stumble(anyhow!("2")).is_ok());
        assert!(task.stumble(anyhow!("3")).is_err());
    }

    #[test]
    fn remembers_only_the_latest_exchanges() {
        let mut memory = Memory::default();
        for number in 0..6 {
            memory.add(Exchange {
                request: number.to_string(),
                done: Vec::new(),
                said: String::new(),
            });
        }
        let requests: Vec<String> = memory.recall().into_iter().map(|one| one.request).collect();
        assert_eq!(requests, ["2", "3", "4", "5"]);
    }
}
