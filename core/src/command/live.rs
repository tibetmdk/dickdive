//! Opens and closes the view of the screen for each request.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::task::JoinHandle;

use super::consent::Consent;
use super::doer::Doer;
use super::reply::Reply;
use super::run::Commander;
use super::watch::{Watch, Wish};
use crate::live::Link;
use crate::senses::Screen;
use crate::settings;
use crate::shell::Bubble;

/// How long a connection opened ahead is kept for the request.
const KEPT_READY: Duration = Duration::from_secs(40);
/// Later requests are not about the earlier ones any more.
const REMEMBERED: Duration = Duration::from_secs(600);

/// What outlives a single request.
#[derive(Clone, Default)]
pub struct Live {
    pub consent: Consent,
    ready: Arc<Mutex<Option<Ready>>>,
    earlier: Arc<Mutex<Option<(Instant, String)>>>,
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
        let link = tokio::spawn(connect(self.earlier()));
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
        connect(self.earlier()).await
    }

    fn earlier(&self) -> Option<String> {
        let earlier = self.earlier.lock().unwrap();
        let (_, handle) = earlier
            .as_ref()
            .filter(|(at, _)| at.elapsed() < REMEMBERED)?;
        Some(handle.clone())
    }

    pub fn is_conversing(&self) -> bool {
        *self.is_conversing.lock().unwrap()
    }
}

/// An earlier conversation that cannot be continued is no reason to fail.
async fn connect(earlier: Option<String>) -> Result<Link> {
    if let Some(earlier) = earlier {
        match Link::open(Some(&earlier)).await {
            Ok(link) => return Ok(link),
            Err(error) => tracing::info!("starting afresh: {error:#}"),
        }
    }
    Link::open(None).await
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
        self.keep_handle(&watch);
        // From here on trying another way could do things twice.
        let answer = result.unwrap_or_else(|error| Some(format!("Olmadı: {error:#}")));
        Ok(answer.unwrap_or_default().into())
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
        *self.live.is_conversing.lock().unwrap() = false;
        self.keep_handle(&watch);
        match result {
            Ok(_) => self.overlay.hide_bubble(),
            Err(error) => {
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
            browser: self.browser.clone(),
            overlay: self.overlay.clone(),
            hand,
            consent: self.live.consent.clone(),
            screen: work_screen,
            typed: Arc::default(),
            previous: Arc::default(),
        };
        Ok(Watch::new(link, screen, doer))
    }

    fn keep_handle(&self, watch: &Watch) {
        if let Some(handle) = &watch.handle {
            *self.live.earlier.lock().unwrap() = Some((Instant::now(), handle.clone()));
        }
    }
}
