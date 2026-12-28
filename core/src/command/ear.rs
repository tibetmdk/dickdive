//! Tells what is said to the assistant from what is said to somebody else, while
//! the microphone is open. The judge does that at the same time as the model
//! thinks about it, so there is little to wait for.

use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::halt::has_ended;
use super::watch::Watch;
use crate::judge::{Judge, Meant, Speech};
use crate::shell::Bubble;

/// Below this it was said to somebody else. Rather low, because a request that
/// is not heard is worse than a word too many, which the model may still ignore.
const FOR_US: f64 = 0.4;
const REPEATS: f64 = 0.5;
/// What is said after this long is a sentence of its own.
const PAUSE: Duration = Duration::from_millis(1200);

pub const ASIDE: &str = "yapılmadı: kişi bunu sana değil, yanındaki ya da telefondaki birine söyledi. Hiçbir şey yapma, cevap da verme, sana bir şey söylenene kadar bekle";

pub struct Ear {
    pub judge: Judge,
    sentence: String,
    heard_at: Option<Instant>,
    /// The model has begun to answer it, so what follows is another one.
    is_over: bool,
    /// When something else happened last, before this sentence.
    quiet_since: Instant,
    /// Whoever has just pressed the keys speaks to the assistant.
    is_first: bool,
    asked: Option<JoinHandle<Option<Meant>>>,
    /// The last sentence was for somebody else, and nothing was asked for since.
    pub is_aside: bool,
}

impl Ear {
    pub fn new(judge: Judge) -> Self {
        Self {
            judge,
            sentence: String::new(),
            heard_at: None,
            is_over: false,
            quiet_since: Instant::now(),
            is_first: true,
            asked: None,
            is_aside: false,
        }
    }

    /// More of what the person says. `quiet_since` is when something happened last.
    pub fn hear(&mut self, words: &str, quiet_since: Instant) {
        let now = Instant::now();
        let has_paused = self.heard_at.is_none_or(|at| at + PAUSE < now);
        if has_paused || self.is_over || has_ended(&self.sentence) {
            self.is_over = false;
            self.is_first &= self.sentence.is_empty();
            self.sentence.clear();
            self.quiet_since = quiet_since;
        }
        self.sentence.push_str(words);
        self.heard_at = Some(now);
        self.is_aside = false;
    }

    /// It was quiet for so long that anybody may be spoken to next.
    pub fn grow_wary(&mut self) {
        self.is_first = false;
    }

    pub fn end_sentence(&mut self) {
        self.is_over = true;
    }

    /// Asks what is meant. Only the latest question counts.
    pub fn ask(&mut self, request: &str, earlier: Option<String>, said: String) {
        self.forget();
        if !self.judge.is_there() {
            return;
        }
        let speech = Speech {
            words: self.sentence.clone(),
            request: request.to_owned(),
            earlier: earlier.unwrap_or_default(),
            since: self.quiet_since.elapsed(),
            said,
        };
        let judge = self.judge.clone();
        self.asked = Some(tokio::spawn(async move { judge.meaning(speech).await }));
    }

    fn forget(&mut self) {
        if let Some(asked) = self.asked.take() {
            asked.abort();
        }
    }

    pub fn is_undecided(&self) -> bool {
        self.asked.is_some()
    }

    /// Waits for the judge, forever when nothing was asked. Nothing is lost when
    /// the wait is given up.
    pub async fn judged(&mut self) -> Option<Meant> {
        let Some(asked) = &mut self.asked else {
            return std::future::pending().await;
        };
        let meant = asked.await;
        self.asked = None;
        meant.ok().flatten()
    }
}

impl Drop for Ear {
    fn drop(&mut self) {
        self.forget();
    }
}

impl Watch {
    /// Takes note of what was meant, and drops what was said to somebody else.
    /// Returns whether it was.
    pub(super) async fn heed(&mut self, meant: Option<Meant>) -> bool {
        let Some(meant) = meant else {
            return false;
        };
        self.talk.repeats = Some(meant.repeats >= REPEATS);
        // What was typed was not heard at all, and nothing disturbs it.
        if self.microphone.is_none() {
            return false;
        }
        if self.ear.is_first || meant.for_us >= FOR_US {
            self.doer.hush.set(true);
            return false;
        }
        tracing::info!("said to somebody else");
        self.talk.take_back(&self.ear.sentence);
        // The model still has to go on with what it was asked for before.
        self.ear.is_aside = self.talk.request.trim().is_empty();
        if self.queue.is_busy() {
            self.overlay().update_asked(&self.talk.request);
        } else if self.ear.is_aside {
            // Talk in the room does not keep the conversation open.
            self.active_at = self.ear.quiet_since;
            self.overlay().show_asked("", Bubble::Ready);
        } else {
            // It has broken off the model's thoughts about the request.
            self.ask(&self.queue.steps.next(&self.talk.request)).await;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusts_only_the_first_sentence() {
        let mut ear = Ear::new(Judge::none());
        let long_ago = Instant::now();
        ear.hear("Brave'i", long_ago);
        ear.hear(" aç.", long_ago);
        assert!(ear.is_first);
        assert_eq!(ear.sentence, "Brave'i aç.");
        ear.hear("Kanka", long_ago);
        ear.hear(" geliyorum.", long_ago);
        assert!(!ear.is_first);
        assert_eq!(ear.sentence, "Kanka geliyorum.");
        ear.hear("Kapıyı kapat", long_ago);
        ear.end_sentence();
        ear.hear("Biraz daha", long_ago);
        assert_eq!(ear.sentence, "Biraz daha");
    }
}
