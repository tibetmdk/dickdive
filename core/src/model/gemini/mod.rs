//! Client for the Gemini API.

mod call;
mod functions;
mod request;
mod stream;

use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use futures_util::StreamExt;
use futures_util::future::select_ok;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Client, Response, StatusCode};
use serde_json::Value;
use tokio::sync::mpsc;

use super::{Effort, Prompt, Step};
use crate::settings;
use stream::Decoder;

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
        })
    }

    /// Opens the connection early, so the first request does not wait for it.
    pub async fn warm_up(&self) {
        let url = format!("{}/models/{}", self.base_url, MAIN);
        if let Err(error) = self.http.get(url).send().await {
            tracing::warn!(%error, "the model cannot be reached");
        }
    }

    /// Sends the prompt and passes on each step the moment it arrives.
    pub async fn respond(
        &self,
        prompt: &Prompt,
        effort: Effort,
        steps: mpsc::Sender<Step>,
    ) -> Result<()> {
        let mut body = self.start(prompt, effort).await?.bytes_stream();
        let mut decoder = Decoder::default();
        while let Some(chunk) = body.next().await {
            let chunk = chunk.context("modelle bağlantı koptu")?;
            for step in decoder.push(&chunk)? {
                steps.send(step).await?;
            }
        }
        Ok(())
    }

    /// Returns whichever answer starts first. The main model usually wins, and
    /// then the backup is never asked.
    async fn start(&self, prompt: &Prompt, effort: Effort) -> Result<Response> {
        let body = request::body(prompt, effort);
        let mut main = Box::pin(self.ask(MAIN, &body));
        let backup = Box::pin(self.ask(BACKUP, &body));

        let first = match tokio::time::timeout(PATIENCE, &mut main).await {
            Ok(Err(refusal)) if refusal.is_temporary => backup.await,
            Ok(answer) => answer,
            Err(_) => select_ok([main, backup]).await.map(|(answer, _)| answer),
        };
        first.map_err(|refusal| refusal.reason)
    }

    async fn ask(&self, model: &str, body: &Value) -> Result<Response, Refusal> {
        let url = format!(
            "{}/models/{model}:streamGenerateContent?alt=sse",
            self.base_url
        );
        let result = self.http.post(url).json(body).send().await;
        let response = result.map_err(|error| {
            tracing::warn!(model, %error, "the model did not answer");
            Refusal {
                reason: anyhow!("model cevap vermedi, tekrar dene"),
                is_temporary: true,
            }
        })?;
        let status = response.status();
        if status.is_success() {
            tracing::debug!(model, "answering");
            return Ok(response);
        }
        tracing::warn!(model, %status, "the model refused");
        let details = response.text().await.unwrap_or_default();
        Err(Refusal {
            reason: explain(status, &details),
            is_temporary: is_temporary(status),
        })
    }
}

struct Refusal {
    reason: anyhow::Error,
    /// Whether another model may still answer.
    is_temporary: bool,
}

fn is_temporary(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn explain(status: StatusCode, details: &str) -> anyhow::Error {
    match status {
        StatusCode::TOO_MANY_REQUESTS if details.contains("PerDay") => {
            anyhow!("bugünkü ücretsiz kullanım hakkı bitti, yarın yenilenir")
        }
        StatusCode::TOO_MANY_REQUESTS => {
            anyhow!("ücretsiz kullanım sınırı doldu, bir dakika sonra tekrar dene")
        }
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => anyhow!("API anahtarı kabul edilmedi"),
        status if status.is_server_error() => anyhow!("model şu an çok yoğun, tekrar dene"),
        status => anyhow!("model isteği reddetti ({status})"),
    }
}
