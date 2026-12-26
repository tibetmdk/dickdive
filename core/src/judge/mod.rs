//! Asks a small, fast model yes-or-no questions. It answers with how likely a yes
//! is, and never with text. Everything goes on without it when it is not set up or
//! does not answer in time.

mod questions;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::Client;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::{Instant, timeout};

use crate::settings;

/// The probabilities shift between versions, so it stays the one that was measured.
const MODEL: &str = "jev-1.16.0";
pub const ADDRESS: &str = "https://api.typesafe.ai";
/// An answer takes 0.2 to 0.4 seconds.
const PATIENCE: Duration = Duration::from_millis(700);
/// After this many failures in a row it is left alone for a while.
const FAILURES: u32 = 3;
const REST: Duration = Duration::from_secs(60);

/// What was said, and what it may be about.
#[derive(Debug, Clone, Default)]
pub struct Speech {
    /// The last sentence.
    pub words: String,
    /// Everything that was asked for since the last answer.
    pub request: String,
    pub earlier: String,
    pub since: Duration,
    /// The last answer of the assistant.
    pub said: String,
}

/// How likely each of these is, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meant {
    /// It was said to the assistant and not to somebody else.
    pub for_us: f64,
    /// The same thing is to be done several times.
    pub repeats: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    pub is_finished: f64,
    pub is_stuck: f64,
}

#[derive(Clone)]
pub struct Judge(Option<Arc<Inner>>);

struct Inner {
    http: Client,
    address: String,
    /// Failures in a row, and when the last one was.
    failed: Mutex<Option<(u32, Instant)>>,
}

#[derive(Deserialize)]
struct Reply {
    answers: HashMap<String, Answer>,
}

#[derive(Deserialize)]
struct Answer {
    noul: f64,
}

/// Without a key there is nobody to ask.
impl Default for Judge {
    fn default() -> Self {
        let inner = Inner::new().inspect_err(|error| tracing::info!("no judge: {error:#}"));
        Self(inner.ok().map(Arc::new))
    }
}

impl Judge {
    #[cfg(test)]
    pub fn none() -> Self {
        Self(None)
    }

    /// Opens the connection early, so that the first question does not wait for it.
    pub fn wake(&self) {
        if let Some(inner) = self.0.clone() {
            tokio::spawn(async move { inner.http.get(&inner.address).send().await });
        }
    }

    pub fn is_set_up(&self) -> bool {
        self.0.is_some()
    }

    /// Whether it answers these days.
    pub fn is_there(&self) -> bool {
        self.0.as_ref().is_some_and(|inner| !inner.is_resting())
    }

    pub async fn meaning(&self, speech: Speech) -> Option<Meant> {
        let state = json!({
            "last_words": speech.words.trim(),
            "request": speech.request.trim(),
            "last_request": speech.earlier.trim(),
            "seconds_since": speech.since.as_secs(),
            "assistant_said": speech.said.trim(),
        });
        let answers = self.ask(state, questions::meaning()).await?;
        Some(Meant {
            for_us: *answers.get("for_us")?,
            repeats: *answers.get("repeats")?,
        })
    }

    pub async fn standing(&self, request: String, steps: Vec<String>) -> Option<Standing> {
        let state = json!({ "request": request.trim(), "steps": steps });
        let answers = self.ask(state, questions::standing()).await?;
        Some(Standing {
            is_finished: *answers.get("finished")?,
            is_stuck: *answers.get("stuck")?,
        })
    }

    /// How likely a click is to do harm.
    pub async fn harm(&self, name: &str, effect: Option<&str>, app: &str) -> Option<f64> {
        let state = json!({ "name": name, "effect": effect.unwrap_or_default(), "app": app });
        let answers = self.ask(state, questions::harm()).await?;
        answers.get("harm").copied()
    }

    async fn ask(&self, state: Value, questions: Value) -> Option<HashMap<String, f64>> {
        let inner = self.0.as_ref().filter(|inner| !inner.is_resting())?;
        let started = Instant::now();
        let answers = timeout(PATIENCE, inner.ask(&state, &questions)).await;
        let answers = answers.context("no answer in time").flatten();
        inner.note(answers.is_ok());
        match answers {
            Ok(answers) => {
                tracing::info!(took = ?started.elapsed(), ?answers, "judged");
                tracing::debug!(%state, "judged this");
                Some(answers)
            }
            Err(error) => {
                tracing::warn!("the judge failed: {error:#}");
                None
            }
        }
    }
}

impl Inner {
    fn new() -> Result<Self> {
        let mut key = HeaderValue::from_str(&format!("Bearer {}", settings::judge_key()?))?;
        key.set_sensitive(true);
        let http = Client::builder()
            .default_headers(HeaderMap::from_iter([(AUTHORIZATION, key)]))
            .pool_idle_timeout(None)
            .build()?;
        let address = settings::judge_url().unwrap_or_else(|| ADDRESS.to_owned());
        Ok(Self {
            http,
            address,
            failed: Mutex::default(),
        })
    }

    async fn ask(&self, state: &Value, questions: &Value) -> Result<HashMap<String, f64>> {
        let body = json!({ "model": MODEL, "state": state, "questions": questions });
        let url = format!("{}/v1/systemone", self.address);
        let response = self.http.post(url).json(&body).send().await?;
        let status = response.status();
        if !status.is_success() {
            bail!("{status}: {}", response.text().await.unwrap_or_default());
        }
        let reply: Reply = response.json().await?;
        let answers = reply.answers.into_iter();
        Ok(answers.map(|(name, answer)| (name, answer.noul)).collect())
    }

    fn is_resting(&self) -> bool {
        let failed = self.failed.lock().unwrap();
        failed.is_some_and(|(times, at)| times >= FAILURES && at.elapsed() < REST)
    }

    fn note(&self, is_fine: bool) {
        let mut failed = self.failed.lock().unwrap();
        *failed = match is_fine {
            true => None,
            false => Some((failed.map_or(1, |(times, _)| times + 1), Instant::now())),
        };
    }
}
