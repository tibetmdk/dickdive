//! Client for the Gemini API.

mod call;
mod functions;
mod request;
mod stream;

use std::time::Duration;

use anyhow::{Context, Result, anyhow};
use futures_util::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Client, Response, StatusCode};
use tokio::sync::mpsc;

use super::{Effort, Prompt, Step};
use crate::settings;
use stream::Decoder;

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";

/// Tried in order: the later ones only step in when the first is overloaded or
/// its quota is used up.
const MODELS: [&str; 2] = ["gemini-3.5-flash-lite", "gemini-3.1-flash-lite"];

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const SILENCE_TIMEOUT: Duration = Duration::from_secs(5);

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
        let url = format!("{}/models/{}", self.base_url, MODELS[0]);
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

    async fn start(&self, prompt: &Prompt, effort: Effort) -> Result<Response> {
        let body = request::body(prompt, effort);
        let mut failure = anyhow!("model seçilmemiş");
        for model in MODELS {
            let url = format!(
                "{}/models/{model}:streamGenerateContent?alt=sse",
                self.base_url
            );
            let response = match self.http.post(url).json(&body).send().await {
                Ok(response) => response,
                Err(error) => {
                    tracing::warn!(model, %error, "the model did not answer");
                    failure = anyhow!("modele ulaşılamadı, internetini kontrol et");
                    continue;
                }
            };
            let status = response.status();
            if status.is_success() {
                return Ok(response);
            }
            tracing::warn!(model, %status, "the model refused");
            failure = explain(status);
            if !is_temporary(status) {
                break;
            }
        }
        Err(failure)
    }
}

fn is_temporary(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn explain(status: StatusCode) -> anyhow::Error {
    match status {
        StatusCode::TOO_MANY_REQUESTS => {
            anyhow!("ücretsiz kullanım sınırı doldu, biraz sonra tekrar dene")
        }
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => anyhow!("API anahtarı kabul edilmedi"),
        status if status.is_server_error() => anyhow!("model şu an çok yoğun, tekrar dene"),
        status => anyhow!("model isteği reddetti ({status})"),
    }
}
