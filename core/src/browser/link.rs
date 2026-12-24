//! Sends requests to the browser and matches the answers to them.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};

use super::protocol::{Page, Request, Response, Snapshot};

const REPLY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Default)]
pub struct BrowserLink {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct Shared {
    next_id: AtomicU64,
    outgoing: Mutex<Option<mpsc::UnboundedSender<String>>>,
    pending: Mutex<HashMap<u64, oneshot::Sender<Response>>>,
}

impl BrowserLink {
    /// Lists what is on screen; the text of the page is only read when asked for.
    pub async fn snapshot(&self, with_text: bool) -> Result<Snapshot> {
        self.request("page.snapshot", json!({ "withText": with_text }))
            .await
    }

    pub async fn click(&self, page: &Page, reference: u64) -> Result<()> {
        self.request::<IgnoredAny>(
            "element.click",
            json!({ "ref": reference, "page": page.id }),
        )
        .await?;
        Ok(())
    }

    /// Accepts connections from the browser host. The newest one wins.
    pub async fn serve(self, listener: UnixListener) -> Result<()> {
        loop {
            let (stream, _) = listener.accept().await?;
            tracing::info!("browser connected");
            tokio::spawn(self.clone().handle(stream));
        }
    }

    async fn request<T: DeserializeOwned>(&self, method: &str, params: Value) -> Result<T> {
        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, receiver) = oneshot::channel();
        self.shared.pending.lock().unwrap().insert(id, sender);

        let sent = self.send(&Request { id, method, params });
        let reply = match sent {
            Ok(()) => tokio::time::timeout(REPLY_TIMEOUT, receiver).await,
            Err(error) => {
                self.forget(id);
                return Err(error);
            }
        };
        self.forget(id);

        let response = reply
            .with_context(|| format!("Brave cevap vermedi ({method})"))?
            .context("Brave bağlantısı koptu")?;
        match response.error {
            Some(error) => bail!(error),
            None => Ok(serde_json::from_value(response.result)?),
        }
    }

    fn send(&self, request: &Request) -> Result<()> {
        let line = serde_json::to_string(request)? + "\n";
        let outgoing = self.shared.outgoing.lock().unwrap();
        outgoing
            .as_ref()
            .and_then(|sender| sender.send(line).ok())
            .ok_or_else(|| anyhow!("Brave bağlı değil"))
    }

    fn forget(&self, id: u64) {
        self.shared.pending.lock().unwrap().remove(&id);
    }

    async fn handle(self, stream: UnixStream) {
        let (reader, mut writer) = stream.into_split();
        let (sender, mut outgoing) = mpsc::unbounded_channel::<String>();
        *self.shared.outgoing.lock().unwrap() = Some(sender);

        let writing = async {
            while let Some(line) = outgoing.recv().await {
                if writer.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        };
        let reading = async {
            let mut lines = BufReader::new(reader).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                self.resolve(&line);
            }
        };
        tokio::select! { () = writing => {}, () = reading => {} }
        tracing::info!("browser disconnected");
    }

    fn resolve(&self, line: &str) {
        match serde_json::from_str::<Response>(line) {
            Ok(response) => {
                if let Some(sender) = self.shared.pending.lock().unwrap().remove(&response.id) {
                    let _ = sender.send(response);
                }
            }
            Err(error) => tracing::warn!(%error, "unreadable message from the browser"),
        }
    }
}
