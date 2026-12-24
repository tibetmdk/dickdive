//! The person's word on a deed that is about to be done.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

use super::parse::{Command, parse};

const PERSON_ANSWERS: Duration = Duration::from_secs(60);

/// A question the person has not answered yet.
#[derive(Clone, Default)]
pub struct Consent(Arc<Mutex<Option<oneshot::Sender<bool>>>>);

impl Consent {
    pub fn is_awaited(&self) -> bool {
        let waiting = self.0.lock().unwrap();
        waiting.as_ref().is_some_and(|answer| !answer.is_closed())
    }

    /// Returns whether there was a question to answer.
    pub fn give(&self, yes: bool) -> bool {
        let waiting = self.0.lock().unwrap().take();
        waiting.is_some_and(|answer| answer.send(yes).is_ok())
    }

    pub async fn wait(&self) -> bool {
        let (sender, answer) = oneshot::channel();
        *self.0.lock().unwrap() = Some(sender);
        matches!(timeout(PERSON_ANSWERS, answer).await, Ok(Ok(true)))
    }

    /// Takes a typed or spoken yes or no when that is what is waited for.
    pub fn settle(&self, words: &str) -> bool {
        self.is_awaited()
            && match parse(words) {
                Some(Command::Approve) => self.give(true),
                Some(Command::Decline) => self.give(false),
                _ => false,
            }
    }
}
