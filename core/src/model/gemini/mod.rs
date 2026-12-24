//! Client for the Gemini API.

mod decoder;
mod request;
mod rest;

use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use futures_util::{StreamExt, stream};
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Client, Response, StatusCode};
use serde_json::Value;

use super::provider::{Refusal, Steps, first_answer};
use super::{Effort, Prompt};
use crate::settings;
use decoder::Decoder;
use rest::{Limit, Rest};

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

const MAIN: &str = "gemini-3.5-flash-lite";
/// Has a quota of its own, and is rarely slow at the same moment as the main one.
const BACKUP: &str = "gemini-3.1-flash-lite";

/// How long the main model gets before the backup is asked as well.
const PATIENCE: Duration = Duration::from_millis(1200);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const SILENCE_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Clone)]
pub struct Gemini {
    http: Client,
    base_url: String,
    rest: Rest,
}

impl Gemini {
    pub fn new() -> Result<Self> {
        let mut key = HeaderValue::from_str(&settings::model_key()?)
            .context("API anahtarında geçersiz karakter var")?;
        key.set_sensitive(true);

        let http = Client::builder()
            .default_headers(HeaderMap::from_iter([("x-goog-api-key".parse()?, key)]))
            .connect_timeout(CONNECT_TIMEOUT)
            .read_timeout(SILENCE_TIMEOUT)
            .pool_idle_timeout(None)
            .build()?;
        Ok(Self {
            http,
            base_url: settings::model_url().unwrap_or_else(|| BASE_URL.to_owned()),
            rest: Rest::default(),
        })
    }

    /// Opens the connection early, so the first request does not wait for it.
    pub async fn warm_up(&self) {
        let url = format!("{}/models/{}", self.base_url, MAIN);
        if let Err(error) = self.http.get(url).send().await {
            tracing::warn!(%error, "the model cannot be reached");
        }
    }

    /// Returns once the answer has begun. The main model usually wins, and then
    /// the backup is never asked.
    pub async fn start(&self, prompt: &Prompt, effort: Effort) -> Result<Steps, Refusal> {
        let body = request::body(prompt, effort);
        let response =
            first_answer(self.ask(MAIN, &body), self.ask(BACKUP, &body), PATIENCE).await?;
        Ok(read(response))
    }

    async fn ask(&self, model: &'static str, body: &Value) -> Result<Response, Refusal> {
        if let Some(limit) = self.rest.of(model) {
            return Err(Refusal::temporary(explain_limit(limit)));
        }
        let url = format!(
            "{}/models/{model}:streamGenerateContent?alt=sse",
            self.base_url
        );
        let result = self.http.post(url).json(body).send().await;
        let response = result.map_err(|error| {
            tracing::warn!(model, %error, "the model did not answer");
            Refusal::temporary(anyhow!("model cevap vermedi, tekrar dene"))
        })?;
        let status = response.status();
        if status.is_success() {
            tracing::debug!(model, "answering");
            return Ok(response);
        }
        tracing::warn!(model, %status, "the model refused");
        if status == StatusCode::TOO_MANY_REQUESTS {
            let details = response.text().await.unwrap_or_default();
            let limit = match details.contains("PerDay") {
                true => Limit::Day,
                false => Limit::Minute,
            };
            self.rest.begin(model, limit);
            return Err(Refusal::temporary(explain_limit(limit)));
        }
        Err(Refusal {
            reason: explain(status),
            is_temporary: status.is_server_error(),
        })
    }
}

fn read(response: Response) -> Steps {
    let mut decoder = Decoder::default();
    response
        .bytes_stream()
        .flat_map(move |chunk| {
            let steps = chunk
                .context("modelle bağlantı koptu")
                .and_then(|chunk| decoder.push(&chunk));
            stream::iter(match steps {
                Ok(steps) => steps.into_iter().map(Ok).collect(),
                Err(error) => vec![Err(error)],
            })
        })
        .boxed()
}

fn explain_limit(limit: Limit) -> anyhow::Error {
    match limit {
        Limit::Day => anyhow!("bugünkü ücretsiz kullanım hakkı bitti, yarın yenilenir"),
        Limit::Minute => anyhow!("ücretsiz kullanım sınırı doldu, bir dakika sonra tekrar dene"),
    }
}

fn explain(status: StatusCode) -> anyhow::Error {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => anyhow!("API anahtarı kabul edilmedi"),
        status if status.is_server_error() => anyhow!("model şu an çok yoğun, tekrar dene"),
        status => anyhow!("model isteği reddetti ({status})"),
    }
}
