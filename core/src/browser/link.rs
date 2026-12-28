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

use super::protocol::{
    Around, Arrived, Brought, Chosen, Filled, Focus, FoundWords, Inspected, Media, MediaCommand,
    Named, News, Page, Place, Rect, Request, Response, Revealed, Screenshot, Snapshot, Stale,
    Unsent, Whereabouts,
};

const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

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
    /// Lists what is on screen. A full reading adds the rest of the page and its text.
    pub async fn snapshot(&self, full: bool) -> Result<Snapshot> {
        self.request("page.snapshot", json!({ "full": full })).await
    }

    /// Scrolls to an element and returns where it is on screen now.
    pub async fn reveal(&self, page: &Page, reference: u64) -> Result<Rect> {
        let params = json!({ "ref": reference, "page": page.id });
        let revealed: Revealed = self.request("element.reveal", params).await?;
        Ok(revealed.rect)
    }

    pub async fn click(&self, page: &Page, reference: u64) -> Result<()> {
        let params = json!({ "ref": reference, "page": page.id });
        self.tell("element.click", params).await
    }

    /// Replaces the text of a field, and presses Enter when `submit` is set.
    pub async fn type_text(
        &self,
        page: &Page,
        reference: u64,
        text: &str,
        submit: bool,
    ) -> Result<()> {
        let params = json!({ "ref": reference, "page": page.id, "text": text, "submit": submit });
        self.tell("element.type", params).await
    }

    /// Takes a picture of the visible page. Refused when it shows a password field.
    pub async fn screenshot(&self) -> Result<Screenshot> {
        self.request("page.screenshot", json!({})).await
    }

    pub async fn inspect(&self, page: &Page, Place { x, y }: Place) -> Result<Inspected> {
        self.request("place.inspect", json!({ "page": page.id, "x": x, "y": y }))
            .await
    }

    pub async fn focus(&self) -> Result<Focus> {
        self.request("page.focus", json!({})).await
    }

    /// Whether Enter has only begun a new line instead of sending a text.
    pub async fn is_unsent(&self, typed: &str) -> Result<bool> {
        let params = json!({ "typed": typed });
        let Unsent { unsent } = self.request("page.focus", params).await?;
        Ok(unsent)
    }

    /// What has appeared on the page in front since this was last asked.
    pub async fn news(&self) -> Result<News> {
        self.request("page.news", json!({})).await
    }

    /// Brings the only field of this name into view.
    pub async fn find_field(&self, what: &str) -> Result<Brought> {
        self.request("field.find", json!({ "what": what })).await
    }

    /// Writes into that field, or chooses from it. Returns what it holds then.
    pub async fn fill_in(&self, what: &str, text: &str) -> Result<String> {
        let params = json!({ "what": what, "text": text });
        let Filled { text } = self.request("field.fill", params).await?;
        Ok(text)
    }

    /// Chooses from the list at a place.
    pub async fn choose(&self, Place { x, y }: Place, text: &str) -> Result<Chosen> {
        let params = json!({ "x": x, "y": y, "text": text });
        self.request("place.choose", params).await
    }

    /// Scrolls to the only thing of this name, unless it is in view already.
    pub async fn bring(&self, what: &str) -> Result<Brought> {
        self.request("place.bring", json!({ "what": what })).await
    }

    /// Goes to where some words are on the page in front.
    pub async fn find_words(&self, words: &str) -> Result<FoundWords> {
        self.request("page.find", json!({ "words": words })).await
    }

    /// The name of what is at a place on the page in front.
    pub async fn name_at(&self, Place { x, y }: Place) -> Result<Named> {
        self.request("place.name", json!({ "x": x, "y": y })).await
    }

    /// What can be operated around a place on the page in front, and whatever is
    /// called exactly `what`.
    pub async fn around(&self, Place { x, y }: Place, what: &str) -> Result<Around> {
        let params = json!({ "x": x, "y": y, "what": what });
        self.request("place.around", params).await
    }

    /// Controls what plays in a tab, or without a name what can be heard.
    pub async fn control_media(
        &self,
        command: MediaCommand,
        percent: Option<f64>,
        tab: Option<&str>,
    ) -> Result<Media> {
        let params = json!({ "command": command, "percent": percent, "tab": tab });
        self.request("media.control", params).await
    }

    pub async fn click_at(&self, page: &Page, Place { x, y }: Place) -> Result<()> {
        self.tell("place.click", json!({ "page": page.id, "x": x, "y": y }))
            .await
    }

    /// Does something the extension knows by name and answers nothing to.
    pub async fn perform(&self, method: &str, params: Value) -> Result<()> {
        self.tell(method, params).await
    }

    pub async fn scroll(&self, down: bool) -> Result<()> {
        self.tell("page.scroll", json!({ "down": down })).await
    }

    pub async fn open(&self, address: &str) -> Result<()> {
        self.tell("tabs.open", json!({ "url": address })).await
    }

    pub async fn go_back(&self) -> Result<()> {
        self.tell("page.back", json!({})).await
    }

    /// Waits until the page has stopped changing after an action.
    pub async fn settle(&self) -> Result<()> {
        self.tell("page.settle", json!({})).await
    }

    pub async fn whereabouts(&self) -> Result<Whereabouts> {
        self.request("page.whereabouts", json!({})).await
    }

    /// Waits until the page is there, if there is another one than the one that
    /// was `left`. Returns whether there is.
    pub async fn arrive(&self, left: &Whereabouts) -> Result<bool> {
        let Arrived { moved } = self.request("page.arrive", json!(left)).await?;
        Ok(moved)
    }

    /// Accepts connections from the browser host. The newest one wins.
    pub async fn serve(self, listener: UnixListener) -> Result<()> {
        loop {
            let (stream, _) = listener.accept().await?;
            tracing::info!("browser connected");
            tokio::spawn(self.clone().handle(stream));
        }
    }

    /// Sends a request whose answer holds nothing of interest.
    async fn tell(&self, method: &str, params: Value) -> Result<()> {
        self.request::<IgnoredAny>(method, params).await.map(drop)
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
            Some(error) if response.stale => bail!(Stale(error)),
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
