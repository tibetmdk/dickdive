//! The open connection to the model.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use super::wire::{self, Call, Event};
use crate::{journal, settings};

/// Compared on the same tasks: the newer one does not go round in circles.
pub const MODEL: &str = "gemini-4-live";
const SERVICE: &str = "google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";
const OPENING: Duration = Duration::from_secs(6);

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Closed when dropped.
pub struct Link {
    outgoing: mpsc::UnboundedSender<Value>,
    incoming: SplitStream<Socket>,
    /// Read, but not asked for yet.
    events: std::collections::VecDeque<Event>,
}

impl Link {
    /// Connects and waits until the model is ready. Nothing is shown to it yet.
    ///
    /// Every request gets a connection of its own: continuing an earlier one made
    /// each step take three times as long. `names` are likely to be said.
    pub async fn open(names: &[String]) -> Result<Self> {
        timeout(OPENING, Self::connect(names))
            .await
            .context("canlı bağlantı kurulamadı")?
    }

    async fn connect(names: &[String]) -> Result<Self> {
        let address = settings::live_url()
            .unwrap_or_else(|| "wss://generativelanguage.googleapis.com".to_owned());
        let mut request = format!("{address}/ws/{SERVICE}").into_client_request()?;
        let mut key: tokio_tungstenite::tungstenite::http::HeaderValue =
            settings::model_key()?.parse()?;
        key.set_sensitive(true);
        request.headers_mut().insert("x-goog-api-key", key);

        let (socket, _) = connect_async(request).await?;
        let (sink, incoming) = socket.split();
        let (outgoing, messages) = mpsc::unbounded_channel();
        tokio::spawn(write(sink, messages));
        let mut link = Self {
            outgoing,
            incoming,
            events: Default::default(),
        };
        link.send(wire::setup(MODEL, names));
        while !matches!(link.next().await?, Event::Ready) {}
        Ok(link)
    }

    /// Waits for the next event. Nothing is lost when the wait is given up.
    pub async fn next(&mut self) -> Result<Event> {
        loop {
            if let Some(event) = self.events.pop_front() {
                match &event {
                    Event::Call(call) => {
                        tracing::debug!(name = call.name, args = %call.args, "the model wants");
                    }
                    event => tracing::debug!(?event, "from the model"),
                }
                return Ok(event);
            }
            let message = self.incoming.next().await;
            match message.context("canlı bağlantı koptu")?? {
                Message::Text(text) => self.events.extend(wire::read(text.as_bytes())?),
                Message::Binary(bytes) => self.events.extend(wire::read(&bytes)?),
                Message::Close(Some(reason)) => bail!("canlı bağlantı kapandı: {}", reason.reason),
                _ => {}
            }
        }
    }

    /// Tells something the next request may be about. The model does not react.
    pub fn mention(&self, text: &str) {
        tracing::debug!(text, "mentioned");
        self.send(wire::mention(text));
    }

    /// The same with a picture that is only for information.
    pub fn mention_picture(&self, text: &str, jpeg: &[u8]) {
        let picture = journal::keep(jpeg);
        tracing::debug!(picture, text, "mentioned");
        self.send(wire::mention_picture(text, jpeg));
    }

    /// `note` tells what is in the picture.
    pub fn ask(&self, text: &str, note: Option<&str>, jpeg: &[u8]) {
        let picture = journal::keep(jpeg);
        tracing::debug!(picture, note, text, "asked");
        self.send(wire::request(text, note, jpeg));
    }

    pub fn show(&self, jpeg: &[u8]) {
        let picture = journal::keep(jpeg);
        tracing::debug!(picture, "shown");
        self.send(wire::picture(jpeg));
    }

    pub fn play(&self, samples: &[u8]) {
        self.send(wire::sound(samples));
    }

    pub fn answer(&self, call: &Call, outcome: &Result<String, String>) {
        tracing::debug!(name = call.name, ?outcome, "told");
        self.send(wire::outcome(call, outcome));
    }

    /// A lost connection shows when reading, so it is not reported here.
    fn send(&self, message: Value) {
        let _ = self.outgoing.send(message);
    }
}

async fn write(mut sink: SplitSink<Socket, Message>, mut messages: mpsc::UnboundedReceiver<Value>) {
    while let Some(message) = messages.recv().await {
        if sink.send(Message::text(message.to_string())).await.is_err() {
            return;
        }
    }
    let _ = sink.close().await;
}
