//! Opens and closes the view of the screen for each request.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::task::JoinHandle;

use super::consent::Consent;
use super::doer::Doer;
use super::notes::Notes;
use super::reply::Reply;
use super::run::Commander;
use super::talk::Wish;
use super::waiting::tell;
use super::watch::Watch;
use crate::aim::Finder;
use crate::live::Link;
use crate::senses::{Microphone, Screen};
use crate::settings;
use crate::shell::{Bubble, Hand};

/// How long a connection opened ahead is kept for the request. After two minutes
/// without a word the other side closes it.
const KEPT_READY: Duration = Duration::from_secs(100);

const SCREENS: &str = "Bilgisayarda birden çok ekran var, görüntüde yalnızca biri görünür. Üst çubuk (saat, sistem tepsisi, uygulama logoları) tek ekrandadır. Aradığın bu görüntüde yoksa yok deme, other_screen ile öteki ekrana bak.";

/// What outlives a single request.
#[derive(Clone, Default)]
pub struct Live {
    pub consent: Consent,
    ready: Arc<Mutex<Option<Ready>>>,
    notes: Notes,
    is_conversing: Arc<AtomicBool>,
}

/// Lasts from the press of the keys until the end of the conversation.
struct Conversing(Arc<AtomicBool>);

impl Drop for Conversing {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

struct Ready {
    since: Instant,
    link: JoinHandle<Result<Link>>,
}

impl Live {
    /// Connects ahead of a request. The screen is not looked at yet.
    pub fn prepare(&self, hand: Hand) {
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
        let link = tokio::spawn(connect(hand));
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

    async fn link(&self, hand: &Hand) -> Result<Link> {
        let ready = self.ready.lock().unwrap().take();
        if let Some(Ready { since, link }) = ready
            && since.elapsed() < KEPT_READY
            && let Ok(Ok(link)) = link.await
        {
            return Ok(link);
        }
        connect(hand.clone()).await
    }

    pub fn is_conversing(&self) -> bool {
        self.is_conversing.load(Ordering::Relaxed)
    }

    fn begin_conversing(&self) -> Conversing {
        self.is_conversing.store(true, Ordering::Relaxed);
        Conversing(self.is_conversing.clone())
    }
}

/// Tells the model from the start which names it may hear.
pub(super) async fn connect(hand: Hand) -> Result<Link> {
    let apps = hand.running_apps().await.unwrap_or_default();
    Link::open(&apps).await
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
    /// anything was done when the model cannot be reached.
    pub(super) async fn converse_aloud(&self) -> Result<()> {
        let _conversing = self.live.begin_conversing();
        // The person speaks as soon as they have pressed the keys. What they say
        // while the connection is made is sent once it is there.
        let microphone = Microphone::open()?;
        let said = String::new();
        self.overlay.show_asked("", Bubble::Listening { said });
        tell(&self.browser, "media.hush");
        let _busy = self.overlay.busy();
        let result = tokio::select! {
            result = async {
                let mut watch = self.open_watch().await?;
                anyhow::Ok(watch.run(Wish::Spoken(microphone)).await)
            } => result,
            () = self.stop_requested() => Ok(Ok(None)),
        };
        tell(&self.browser, "media.unhush");
        tracing::debug!(?result, "the conversation is over");
        match result? {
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
        let (link, screen) = tokio::try_join!(self.live.link(&hand), Screen::watch(&work_screen))?;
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
            is_explained: Arc::default(),
            approved: Arc::default(),
            elsewhere: Arc::default(),
        };
        // Names are easily misheard. These are likely to be meant.
        match doer.hand.running_apps().await {
            Ok(apps) if !apps.is_empty() => link.mention(&format!(
                "Açık uygulamalar: {}. Kişinin söylediği ad bunlardan birine benziyorsa onu kastediyordur.",
                apps.join(", ")
            )),
            _ => {}
        }
        if doer.hand.screens().await.is_ok_and(|all| all.len() > 1) {
            link.mention(SCREENS);
        }
        Ok(Watch::new(link, screen, doer, self.live.notes.clone()))
    }
}
