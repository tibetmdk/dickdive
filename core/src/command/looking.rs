//! Shows the model the screen that the person speaks of. Left to itself it tells
//! what is on the left one while it sees the right one.

use std::time::Duration;

use tokio::time::Instant;

use super::desk::{Spoken, call, spoken_of};
use super::watch::Watch;
use crate::live::Event;
use crate::senses::{shrink, size_of};
use crate::shell::{Bubble, WorkScreen};

/// The same goes for every screen, whichever is seen.
const NEEDS_NO_SIGHT: [&str; 7] = [
    "close_app",
    "move_app",
    "open_app",
    "open_address",
    "other_screen",
    "set_media",
    "set_system",
];
/// What the model has begun before it was shown the other screen comes at once,
/// what it makes of that one takes longer.
const OUTDATED: Duration = Duration::from_millis(700);

const UNSEEN: &str = "yapılmadı: kişi başka bir ekrandan söz etti, onu görmeden bir şey yapma ve söyleme. Şimdi gösteriliyor";

/// How far looking has come for the current request.
#[derive(Default)]
pub struct Looking {
    has_looked: bool,
    /// Until then the model may still be speaking of what it saw before.
    outdated_until: Option<Instant>,
}

impl Looking {
    pub fn start_over(&mut self) {
        self.has_looked = false;
    }

    /// Whether this belongs to what the model saw before.
    fn is_outdated(&mut self, event: &Event) -> bool {
        let Some(until) = self.outdated_until else {
            return false;
        };
        let has_broken_off = matches!(event, Event::Interrupted | Event::TurnOver);
        let is_over = Instant::now() >= until;
        if has_broken_off || is_over {
            self.outdated_until = None;
        }
        !is_over
    }
}

impl Watch {
    /// Turns to the screen that is spoken of before the model does or says
    /// anything about another one. Returns whether the event came to nothing.
    pub(super) async fn looks_first(&mut self, event: &Event) -> bool {
        let is_reaction = matches!(
            event,
            Event::Call(_) | Event::Said(_) | Event::TurnOver | Event::Interrupted
        );
        if !is_reaction {
            return false;
        }
        if self.looking.is_outdated(event) {
            self.refuse(event);
            return true;
        }
        let needs_no_sight = match event {
            Event::Call(call) => NEEDS_NO_SIGHT.contains(&call.name.as_str()),
            event => matches!(event, Event::Interrupted),
        };
        if needs_no_sight || self.queue.is_busy() || self.queue.has_begun() {
            return false;
        }
        if !self.look_where_meant().await {
            return false;
        }
        self.refuse(event);
        self.looking.outdated_until = Some(Instant::now() + OUTDATED);
        true
    }

    fn refuse(&self, event: &Event) {
        if let Event::Call(call) = event {
            self.link.answer(call, &Err(UNSEEN.to_owned()));
        }
    }

    /// Asks about the screens that the request names, unless the model has seen
    /// them. Returns whether it was asked.
    pub(super) async fn look_where_meant(&mut self) -> bool {
        let request = self.talk.request.clone();
        if self.looking.has_looked || request.trim().is_empty() {
            return false;
        }
        let seen = self.doer.screen.name.clone();
        let screens = self.doer.hand.screens().await.unwrap_or_default();
        let spoken = match spoken_of(&request, &screens, &seen) {
            Some(Spoken::One(screen)) if screen.name == seen => return false,
            Some(spoken) => spoken,
            None => return false,
        };
        tracing::info!(?spoken, "looking where the person means");
        self.looking.has_looked = true;
        // The turn that is broken off means nothing any more.
        self.has_called = true;
        self.talk.take_said();
        match spoken {
            Spoken::One(screen) => self.look_at(screen, &screens).await,
            Spoken::All => self.look_at_all(&screens).await,
        }
        self.ask(&request).await;
        true
    }

    async fn look_at(&mut self, screen: WorkScreen, screens: &[WorkScreen]) {
        let name = call(&screen, screens);
        self.show_looking(format!("Bakıyorum: {}", screen.title));
        self.doer.screens.lock().unwrap().glance_at(screen);
        let is_shown = self.sight.follow(&mut self.doer).await.is_none();
        self.link.mention(&match is_shown {
            true => format!("Kişi başka bir ekrandan söz ediyor. Görüntü artık oradan geliyor: {name}. Bundan önceki görüntüler başka ekrandandı, onlara göre cevap verme. Yerleri bu görüntüye göre ver."),
            false => format!("Kişinin söz ettiği ekran gösterilemiyor: {name}. Orada ne olduğunu tahmin etme, göremediğini finish ile söyle."),
        });
    }

    /// The other screens are shown once. The work stays where it is.
    async fn look_at_all(&mut self, screens: &[WorkScreen]) {
        self.show_looking("Ekranlara bakıyorum".to_owned());
        let seen = self.doer.screen.name.clone();
        for screen in screens.iter().filter(|it| it.name != seen) {
            let name = call(screen, screens);
            let size = size_of(screen);
            let taken = async { shrink(&self.doer.hand.closeup(screen.area).await?, size).await };
            match taken.await {
                Ok(jpeg) => self.link.mention_picture(
                    &format!("Bu, kişinin öteki ekranının şimdiki hâli: {name}. Yalnızca bilgi için, burada yer verme."),
                    &jpeg,
                ),
                Err(error) => {
                    tracing::warn!("cannot look at another screen: {error:#}");
                    self.link.mention(&format!("Öteki ekran gösterilemiyor: {name}. Orada ne olduğunu tahmin etme."));
                }
            }
        }
        let name = call(&self.doer.screen, screens);
        self.link.mention(&format!(
            "Şimdi gelecek görüntü ve canlı görüntü şu ekrandan: {name}. Bütün ekranları gördün, isteği hepsine bakarak cevapla."
        ));
    }

    fn show_looking(&self, what: String) {
        self.overlay()
            .show_asked(&self.talk.request, Bubble::Working(what));
    }
}
