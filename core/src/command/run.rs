//! Carries out commands: finds the element, acts on it and shows it on screen.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use tokio::sync::Notify;

use super::converse::Pending;
use super::matching;
use super::parse::{Command, parse};
use crate::browser::{BrowserLink, Element, Snapshot};
use crate::model::Model;
use crate::shell::Overlay;

const GREETING: &str = "Hazırım. Ctrl+Alt+Boşluk ile yazabilirsin.";

#[derive(Clone)]
pub struct Commander {
    pub(super) browser: BrowserLink,
    pub(super) overlay: Overlay,
    /// The reason is kept, so the person learns why there is no model.
    model: Result<Model, Arc<anyhow::Error>>,
    pending: Arc<Mutex<Option<Pending>>>,
    quit: Arc<Notify>,
}

impl Commander {
    pub fn new(browser: BrowserLink, overlay: Overlay, model: Result<Model>) -> Self {
        Self {
            browser,
            overlay,
            model: model.map_err(Arc::new),
            pending: Arc::default(),
            quit: Arc::default(),
        }
    }

    /// Completes when the person asks the assistant to quit.
    pub async fn quit_requested(&self) {
        self.quit.notified().await;
    }

    /// Runs a command and returns the answer, which is also shown in the bubble.
    pub async fn execute(&self, text: &str) -> String {
        let started = Instant::now();
        let result = match parse(text) {
            _ if text.trim().is_empty() => Ok(GREETING.to_owned()),
            Some(command) => self.run(command).await,
            None => self.converse(text).await,
        };
        let answer = result.unwrap_or_else(|error| format!("Olmadı: {error:#}"));
        tracing::info!(elapsed = ?started.elapsed(), "done");
        self.overlay.show_bubble(&answer);
        answer
    }

    async fn run(&self, command: Command) -> Result<String> {
        match command {
            Command::Click(name) => self.click(&name).await,
            Command::Show(name) => self.show(&name).await,
            Command::List => self.list().await,
            Command::Approve => self.approve().await,
            Command::Decline => Ok(self.decline()),
            Command::Quit => {
                self.quit.notify_one();
                Ok("Kapandı".to_owned())
            }
        }
    }

    async fn click(&self, name: &str) -> Result<String> {
        let started = Instant::now();
        let (snapshot, element) = self.find(name).await?;
        self.press(&snapshot, &element).await?;
        let elapsed = started.elapsed().as_millis();
        Ok(format!("“{}” tıklandı ({elapsed} ms)", element.name))
    }

    async fn show(&self, name: &str) -> Result<String> {
        let (snapshot, element) = self.find(name).await?;
        self.overlay
            .highlight(snapshot.layout, element.rect, &element.name);
        Ok(format!("“{}” burada", element.name))
    }

    async fn list(&self) -> Result<String> {
        let elements = self.browser.snapshot(false).await?.elements;
        let lines = elements
            .iter()
            .filter(|element| !element.name.is_empty())
            .map(|element| format!("{:<10} {}", element.role, element.name));
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }

    async fn approve(&self) -> Result<String> {
        let pending = self.pending.lock().unwrap().take();
        let Pending { snapshot, element } = pending.context("onay bekleyen bir işlem yok")?;
        self.press(&snapshot, &element).await?;
        Ok(format!("“{}” tıklandı", element.name))
    }

    pub(super) fn decline(&self) -> String {
        self.pending.lock().unwrap().take();
        "Tamam, yapmıyorum.".to_owned()
    }

    pub(super) fn ask_approval(&self, pending: Pending) {
        *self.pending.lock().unwrap() = Some(pending);
    }

    pub(super) fn model(&self) -> Result<&Model> {
        self.model
            .as_ref()
            .map_err(|reason| anyhow!("yapay zekâ kapalı, {reason:#}"))
    }

    /// Clicks while the cursor glides there; the click does not wait for it.
    pub(super) async fn press(&self, snapshot: &Snapshot, element: &Element) -> Result<()> {
        self.overlay.point_at(snapshot.layout, element.rect);
        self.browser.click(&snapshot.page, element.reference).await
    }

    async fn find(&self, name: &str) -> Result<(Snapshot, Element)> {
        let snapshot = self.browser.snapshot(false).await?;
        let element = matching::find(&snapshot.elements, name)
            .with_context(|| format!("ekranda “{name}” yok"))?
            .clone();
        Ok((snapshot, element))
    }
}
