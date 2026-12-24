//! Answers from the person's own Codex subscription, through the Codex program
//! installed on this computer. It only gets to answer: its tools are off.

mod answer;
mod server;

use std::sync::Arc;

use anyhow::{Result, anyhow};
use futures_util::StreamExt;
use futures_util::stream::{self, BoxStream};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use super::provider::{Refusal, Steps};
use super::{Prompt, tools};
use crate::settings;
use answer::Decoder;
use server::{Event, Server, Turn};

const MODEL: &str = "gpt-6.1-terra";
const EFFORT: &str = "low";

const ANSWER_FORMAT: &str = "\
CEVAP BİÇİMİ
Bu bir yazılım işi değil. Her işlemi tek satırlık bir JSON olarak yaz, başka hiçbir şey ekleme:
{\"name\":\"click\",\"args\":{\"ref\":3,\"remaining\":\"\"}}
Birden çok işlem varsa alt alta satırlar yaz. Metinle cevap vereceksen JSON kullanma, düz yaz.
Kullanabileceğin işlemler:";

#[derive(Clone)]
pub struct Codex {
    program: Arc<std::path::Path>,
    /// Started when first needed, and again if it ever stops.
    server: Arc<Mutex<Option<Arc<Server>>>>,
}

impl Codex {
    /// Returns nothing when Codex is not installed.
    pub fn find() -> Option<Self> {
        Some(Self {
            program: settings::codex_program()?.into(),
            server: Arc::default(),
        })
    }

    pub async fn warm_up(&self) {
        if let Err(error) = self.server().await {
            tracing::warn!("no Codex: {error:#}");
        }
    }

    /// Returns once the answer has begun.
    pub async fn start(&self, prompt: &Prompt) -> Result<Steps, Refusal> {
        let turn = self.begin(prompt).await.map_err(Refusal::temporary)?;
        let mut steps = read(turn);
        match steps.next().await {
            Some(Ok(first)) => Ok(stream::iter([Ok(first)]).chain(steps).boxed()),
            Some(Err(error)) => Err(Refusal::temporary(error)),
            None => Err(Refusal::temporary(anyhow!("Codex boş cevap verdi"))),
        }
    }

    async fn begin(&self, prompt: &Prompt) -> Result<Turn> {
        let server = self.server().await?;
        let thread = json!({
            "model": MODEL,
            "ephemeral": true,
            "sandbox": "read-only",
            "approvalPolicy": "never",
            "baseInstructions": instructions(prompt),
            "developerInstructions": "",
        });
        server.ask(thread, EFFORT, input(prompt)).await
    }

    async fn server(&self) -> Result<Arc<Server>> {
        let mut current = self.server.lock().await;
        if let Some(server) = current.as_ref().filter(|server| server.is_running()) {
            return Ok(server.clone());
        }
        let server = Arc::new(Server::start(&self.program).await?);
        *current = Some(server.clone());
        Ok(server)
    }
}

fn instructions(prompt: &Prompt) -> String {
    let mut text = format!("{}\n\n{ANSWER_FORMAT}", prompt.instructions);
    for tool in tools::declare(prompt.screenshot.is_some()) {
        let parameters = &tool["parameters"]["properties"];
        text += &format!("\n- {}: {} {parameters}", tool["name"], tool["description"]);
    }
    text
}

fn input(prompt: &Prompt) -> Value {
    let text = json!({ "type": "text", "text": prompt.message, "text_elements": [] });
    match &prompt.screenshot {
        Some(screenshot) => {
            let url = format!("data:image/jpeg;base64,{}", screenshot.jpeg);
            json!([{ "type": "image", "url": url }, text])
        }
        None => json!([text]),
    }
}

/// Turns the events of a turn into steps.
fn read(turn: Turn) -> BoxStream<'static, Result<super::Step>> {
    let state = Some((turn, Decoder::default()));
    stream::unfold(state, async |state| {
        let (mut turn, mut decoder) = state?;
        let (steps, state) = match turn.next().await {
            Some(Event::Text(text)) => (decoder.push(&text), Some((turn, decoder))),
            Some(Event::Finished) => (decoder.finish(), None),
            Some(Event::Failed(reason)) => (Err(anyhow!(reason)), None),
            None => (Err(anyhow!("Codex kapandı")), None),
        };
        let steps: Vec<_> = match steps {
            Ok(steps) => steps.into_iter().map(Ok).collect(),
            Err(error) => vec![Err(error)],
        };
        Some((stream::iter(steps), state))
    })
    .flatten()
    .boxed()
}
