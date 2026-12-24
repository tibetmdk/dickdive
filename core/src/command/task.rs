//! A request the model is working on, and what is remembered afterwards.

use std::collections::VecDeque;
use std::time::Instant;

use anyhow::{Result, bail};

use crate::model::{Effort, Exchange};

const MAX_TURNS: u32 = 8;
const MAX_FAILURES: u32 = 3;
/// Tasks still going after this many turns are not simple.
const QUICK_TURNS: u32 = 4;
const REMEMBERED: usize = 4;

#[derive(Debug, Clone)]
pub struct Task {
    pub request: String,
    /// What has been done so far, in the person's language.
    pub progress: Vec<String>,
    turns: u32,
    failures: u32,
    stumbled: bool,
    started: Instant,
}

impl Task {
    pub fn new(request: &str) -> Self {
        Self {
            request: request.to_owned(),
            progress: Vec::new(),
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

    /// Notes a failed step, so the model can try another way.
    pub fn stumble(&mut self, error: anyhow::Error) -> Result<()> {
        self.failures += 1;
        if self.failures == MAX_FAILURES {
            return Err(error);
        }
        self.stumbled = true;
        self.progress.push(format!("Başarısız: {error:#}"));
        Ok(())
    }

    /// What was done, with the time it took.
    pub fn report(&self) -> String {
        let elapsed = self.started.elapsed().as_millis();
        let time = if elapsed < 1000 {
            format!("{elapsed} ms")
        } else {
            format!("{:.1} sn", elapsed as f64 / 1000.0).replace('.', ",")
        };
        let done = self
            .progress
            .iter()
            .filter(|line| !line.starts_with("Başarısız"));
        let lines: Vec<&str> = done.map(String::as_str).collect();
        format!("{} ({time})", lines.join("\n"))
    }
}

/// The last few exchanges, kept only while the assistant runs.
#[derive(Default)]
pub struct Memory(VecDeque<Exchange>);

impl Memory {
    pub fn add(&mut self, request: String, answer: String) {
        if self.0.len() == REMEMBERED {
            self.0.pop_front();
        }
        self.0.push_back(Exchange { request, answer });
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
        assert_eq!(task.next_turn().unwrap(), Effort::Quick);
        assert_eq!(task.next_turn().unwrap(), Effort::Quick);
        assert_eq!(task.next_turn().unwrap(), Effort::Careful);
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
            memory.add(number.to_string(), String::new());
        }
        let requests: Vec<String> = memory.recall().into_iter().map(|one| one.request).collect();
        assert_eq!(requests, ["2", "3", "4", "5"]);
    }
}
