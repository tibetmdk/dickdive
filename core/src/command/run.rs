//! Carries out commands: finds the element, acts on it and shows it on screen.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use tokio::sync::Notify;

use super::approval::Pending;
use super::habits::Habits;
use super::hush::Hush;
use super::learn::Followed;
use super::live::Live;
use super::matching;
use super::parse::{Command, parse};
use super::reflex;
use super::relink::is_quota;
use super::reply::Reply;
use super::task::Memory;
use crate::browser::{BrowserLink, Element, Snapshot};
use crate::model::Model;
use crate::settings;
use crate::shell::{Bubble, Overlay};
use crate::voice::{Finish, Voice};

/// What is allowed for free is counted by the minute.
pub(super) const OUT_OF_QUOTA: &str =
    "Gemini'nin dakikalık ücretsiz sınırı doldu. Bir dakika sonra yeniden dene.";

const GREETING: &str = "Hazırım. Balona yaz ya da mikrofona bas.";

#[derive(Clone)]
pub struct Commander {
    pub(super) browser: BrowserLink,
    pub(super) overlay: Overlay,
    /// The reason is kept, so the person learns why there is no model.
    model: Result<Model, Arc<anyhow::Error>>,
    pub(super) pending: Arc<Mutex<Option<Pending>>>,
    pub(super) memory: Arc<Mutex<Memory>>,
    pub(super) habits: Arc<Mutex<Habits>>,
    /// The habit followed last, until something else happens.
    pub(super) followed: Arc<Mutex<Option<Followed>>>,
    pub(super) live: Live,
    pub(super) hush: Hush,
    pub(super) voice: Voice,
    /// Ends the sentence being spoken.
    pub(super) speaking: Arc<Mutex<Option<Finish>>>,
    stop: Arc<Notify>,
    quit: Arc<Notify>,
}

impl Commander {
    pub fn new(
        browser: BrowserLink,
        overlay: Overlay,
        model: Result<Model>,
        habits: Habits,
    ) -> Self {
        Self {
            hush: Hush::new(browser.clone()),
            browser,
            overlay,
            model: model.map_err(Arc::new),
            pending: Arc::default(),
            memory: Arc::default(),
            habits: Arc::new(Mutex::new(habits)),
            followed: Arc::default(),
            live: Live::default(),
            voice: Voice::default(),
            speaking: Arc::default(),
            stop: Arc::default(),
            quit: Arc::default(),
        }
    }

    /// Completes when the person asks the assistant to quit.
    pub async fn quit_requested(&self) {
        self.quit.notified().await;
    }

    /// Whether the person has a question to answer.
    pub fn is_asking(&self) -> bool {
        self.live.consent.is_awaited()
    }

    /// Takes a yes or no when that is what is waited for.
    pub fn settle_question(&self, text: &str) -> bool {
        self.live.consent.settle(text).is_some()
    }

    /// Runs a command and returns the answer, which is also shown in the bubble.
    pub async fn execute(&self, text: &str) -> Reply {
        if self.settle_question(text) {
            return "Tamam.".to_owned().into();
        }
        if text.trim().is_empty() {
            self.overlay.show_asked("", Bubble::Rest);
            return GREETING.to_owned().into();
        }
        let started = Instant::now();
        tracing::debug!(text, "request");
        let result = match parse(text) {
            // Done with the real mouse where possible, like everything else.
            Some(Command::Click(_) | Command::Show(_)) if settings::uses_live() => {
                self.respond(text).await
            }
            Some(command) => self.run(command).await,
            None => self.respond(text).await,
        };
        let reply = result.unwrap_or_else(|error| format!("Olmadı: {error:#}").into());
        tracing::info!(elapsed = ?started.elapsed(), "done");
        tracing::debug!(?reply, "reply");
        self.overlay.show_asked(text, reply.clone().into_bubble());
        reply
    }

    /// Reacts at once where possible, and thinks about everything else.
    async fn respond(&self, request: &str) -> Result<Reply> {
        if let Some(reflex) = reflex::recognise(request) {
            match self.react(&reflex).await {
                Ok(done) => return Ok(Reply::Done(done)),
                Err(error) => tracing::info!("left to the model: {error:#}"),
            }
        }
        if settings::uses_live() {
            self.overlay
                .show_asked(request, Bubble::Working(String::new()));
            match self.watch_for(request).await {
                Ok(reply) => return Ok(reply),
                Err(error) if is_quota(&error) => return Ok(OUT_OF_QUOTA.to_owned().into()),
                Err(error) => tracing::warn!("cannot watch the screen: {error:#}"),
            }
        }
        if let Some(done) = self.follow_habit(request).await {
            return Ok(Reply::Done(done));
        }
        self.followed.lock().unwrap().take();
        self.overlay
            .show_asked(request, Bubble::Working(String::new()));
        self.converse(request).await
    }

    async fn run(&self, command: Command) -> Result<Reply> {
        let answer = match command {
            Command::Approve => return self.approve().await,
            Command::Click(name) => self.click(&name).await?,
            Command::Show(name) => self.show(&name).await?,
            Command::List => self.list().await?,
            Command::Decline => self.decline(),
            Command::Wrong => self.unlearn(),
            Command::Stop => {
                self.stop();
                "Durdum.".to_owned()
            }
            Command::Quit => {
                self.quit.notify_one();
                "Kapandı".to_owned()
            }
        };
        Ok(answer.into())
    }

    async fn click(&self, name: &str) -> Result<String> {
        let started = Instant::now();
        let (snapshot, element) = self.find(name).await?;
        self.browser
            .click(&snapshot.page, element.reference)
            .await?;
        let elapsed = started.elapsed().as_millis();
        Ok(format!("“{}” tıklandı ({elapsed} ms)", element.name))
    }

    async fn show(&self, name: &str) -> Result<String> {
        let (snapshot, element) = self.find(name).await?;
        self.highlight(&snapshot, &element, &element.name).await?;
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

    pub(super) fn model(&self) -> Result<&Model> {
        self.model
            .as_ref()
            .map_err(|reason| anyhow!("yapay zekâ kapalı, {reason:#}"))
    }

    /// Stops whatever the assistant is working on.
    pub fn stop(&self) {
        self.stop.notify_waiters();
    }

    pub(super) async fn stop_requested(&self) {
        self.stop.notified().await;
    }

    /// Gets ready for a request that is probably about to come.
    pub fn prepare(&self) {
        self.live.prepare(self.overlay.hand());
        if let Ok(model) = self.model.clone() {
            tokio::spawn(async move { model.warm_up().await });
        }
    }

    async fn find(&self, name: &str) -> Result<(Snapshot, Element)> {
        let snapshot = self.browser.snapshot(true).await?;
        let element = matching::find(&snapshot.elements, name)
            .with_context(|| format!("sayfada “{name}” yok"))?
            .clone();
        Ok((snapshot, element))
    }
}
