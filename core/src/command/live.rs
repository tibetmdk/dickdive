//! Opens and closes the view of the screen for each request.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::task::JoinHandle;

use super::consent::Consent;
use super::doer::Doer;
use super::notes::Notes;
use super::reply::Reply;
use super::run::Commander;
use super::watch::{Watch, Wish};
use crate::aim::Finder;
use crate::live::Link;
use crate::senses::Screen;
use crate::settings;
use crate::shell::Bubble;

/// How long a connection opened ahead is kept for the request.
const KEPT_READY: Duration = Duration::from_secs(40);

/// What outlives a single request.
#[derive(Clone, Default)]
pub struct Live {
    pub consent: Consent,
    ready: Arc<Mutex<Option<Ready>>>,
    notes: Notes,
    is_conversing: Arc<Mutex<bool>>,
}

struct Ready {
    since: Instant,
    link: JoinHandle<Result<Link>>,
}

impl Live {
    /// Connects ahead of a request. The screen is not looked at yet.
    pub fn prepare(&self) {
        if !settings::uses_live() {
            return;
        }
        let mut ready = self.ready.lock().unwrap();
        if ready
            .as_ref()
            .is_some_and(|ready| ready.since.elapsed() < KEPT_READY)
        {
            return;
        }
        let since = Instant::now();
        let link = tokio::spawn(Link::open());
        *ready = Some(Ready { since, link });
        drop(ready);
        let live = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(KEPT_READY).await;
            live.ready
                .lock()
                .unwrap()
                .take_if(|ready| ready.since == since);
        });
    }

    async fn link(&self) -> Result<Link> {
        let ready = self.ready.lock().unwrap().take();
        if let Some(Ready { since, link }) = ready
            && since.elapsed() < KEPT_READY
            && let Ok(Ok(link)) = link.await
        {
            return Ok(link);
        }
        Link::open().await
    }

    pub fn is_conversing(&self) -> bool {
        *self.is_conversing.lock().unwrap()
    }
}

impl Commander {
    /// Carries out a typed request on the screen. Fails before anything was done
    /// when the model cannot be reached.
    pub(super) async fn watch_for(&self, request: &str) -> Result<Reply> {
        let mut watch = self.open_watch().await?;
        let _busy = self.overlay.busy();
        let result = tokio::select! {
            result = watch.run(Wish::Typed(request)) => result,
            () = self.stop_requested() => Ok(Some("Durdum.".to_owned())),
        };
        // From here on trying another way could do things twice.
        let answer = result.unwrap_or_else(|error| {
            tracing::warn!("the request broke off: {error:#}");
            Some(format!("Olmadı: {error:#}"))
        });
        Ok(match answer.unwrap_or_default() {
            answer if answer.is_empty() => Reply::Done("Tamam".to_owned()),
            answer => answer.into(),
        })
    }

    /// Listens and acts until the person is done or stops it. Fails before
    /// anything was said when the model cannot be reached.
    pub(super) async fn converse_aloud(&self) -> Result<()> {
        let mut watch = self.open_watch().await?;
        let _busy = self.overlay.busy();
        *self.live.is_conversing.lock().unwrap() = true;
        let result = tokio::select! {
            result = watch.run(Wish::Spoken) => result,
            () = self.stop_requested() => Ok(None),
        };
        tracing::debug!(?result, "the conversation is over");
        *self.live.is_conversing.lock().unwrap() = false;
        match result {
            // Whoever fell silent may still be reading.
            Ok(Some(answer)) => self.overlay.show(Bubble::Answer(answer)),
            Ok(None) => self.overlay.hide_bubble(),
            Err(error) => {
                tracing::warn!("the conversation broke off: {error:#}");
                let sorry = format!("Konuşma kesildi: {error:#}");
                self.overlay.show(Bubble::Answer(sorry));
            }
        }
        Ok(())
    }

    async fn open_watch(&self) -> Result<Watch> {
        let started = Instant::now();
        let hand = self.overlay.hand();
        let work_screen = hand.work_screen().await?;
        let (link, screen) = tokio::try_join!(self.live.link(), Screen::watch(&work_screen))?;
        tracing::info!(elapsed = ?started.elapsed(), "watching the screen");
        let doer = Doer {
            finder: Finder::new(hand.clone(), self.browser.clone()),
            waiting: Arc::default(),
            missed: Arc::default(),
            pointer: Arc::default(),
            closeup: Arc::default(),
            browser: self.browser.clone(),
            overlay: self.overlay.clone(),
            hand,
            consent: self.live.consent.clone(),
            screen: work_screen,
            typed: Arc::default(),
            previous: Arc::default(),
        };
        // Names are easily misheard. These are likely to be meant.
        match doer.hand.running_apps().await {
            Ok(apps) if !apps.is_empty() => link.mention(&format!(
                "Açık uygulamalar: {}. Kişinin söylediği ad bunlardan birine benziyorsa onu kastediyordur.",
                apps.join(", ")
            )),
            _ => {}
        }
        Ok(Watch::new(link, screen, doer, self.live.notes.clone()))
    }
}
