//! Waits until the effect of an action can be seen on the screen.

use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

use super::difference::{Ignored, NEGLIGIBLE};
use super::squares::Light;
use super::{Motion, Picture};
use crate::browser::Rect;

/// The screen has settled when nothing happened for this long.
const QUIET: Duration = Duration::from_millis(150);
/// Some pages never do.
const LONGEST: Duration = Duration::from_millis(1200);

/// A view of the screen for whoever acts on it.
pub struct Settling {
    pictures: watch::Receiver<Picture>,
    /// The pictures of the last moment before, the newest at the end.
    earlier: Vec<Picture>,
}

/// What came of an action.
pub struct Settled {
    pub picture: Picture,
    pub ignored: Ignored,
}

/// What to expect of an action.
#[derive(Debug)]
pub struct Effect {
    /// How long it may take until something happens. Without any time there is
    /// nothing to wait for.
    pub starts: Duration,
    /// Where a button only answers to the pointer. Something else may follow.
    pub button: Option<Rect>,
}

impl Settling {
    pub(super) fn new(pictures: watch::Receiver<Picture>, earlier: Vec<Picture>) -> Self {
        Self { pictures, earlier }
    }

    pub fn latest(&self) -> Picture {
        self.pictures.borrow().clone()
    }

    /// Learns in the background what moves by itself, apart from what is ours.
    pub fn learn(&mut self, ours: Vec<Rect>) -> JoinHandle<Motion> {
        tokio::spawn(Motion::learn(std::mem::take(&mut self.earlier), ours))
    }

    /// Waits until something has happened and is over, or nothing does.
    pub async fn wait(mut self, before: Picture, effect: Effect, ignored: Ignored) -> Settled {
        if effect.starts.is_zero() {
            let picture = self.latest();
            return Settled { picture, ignored };
        }
        let started = Instant::now();
        let nothing_happens = started + effect.starts;
        let mut quiet_at = started;
        let mut has_happened = false;
        let mut base = read(before).await;
        self.pictures.mark_changed();
        loop {
            // Whatever only a button does is not yet what it is there for.
            let ends = match has_happened {
                true => quiet_at,
                false => quiet_at.max(nothing_happens),
            };
            tokio::select! {
                changed = self.pictures.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let picture = self.pictures.borrow_and_update().clone();
                    let Some(now) = read(picture).await else { continue };
                    let Some(earlier) = &base else {
                        base = Some(now);
                        continue;
                    };
                    let mut changes = earlier.changes(&now);
                    ignored.motion.calm_around(&mut changes);
                    for area in &ignored.ours {
                        changes.remove_area(*area);
                    }
                    if changes.count() <= NEGLIGIBLE {
                        continue;
                    }
                    if let Some(button) = effect.button {
                        changes.remove_area(button);
                    }
                    has_happened |= changes.count() > NEGLIGIBLE;
                    quiet_at = Instant::now() + QUIET;
                    base = Some(now);
                }
                () = sleep_until(ends.min(started + LONGEST)) => break,
            }
        }
        Settled {
            picture: self.latest(),
            ignored,
        }
    }
}

async fn read(picture: Picture) -> Option<Light> {
    let work = tokio::task::spawn_blocking(move || Light::read(&picture).ok());
    work.await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::squares::tests::picture;
    use super::*;

    const WHOLE_MENU: [(usize, usize); 8] = [
        (10, 3),
        (11, 3),
        (12, 3),
        (13, 3),
        (10, 4),
        (11, 4),
        (12, 4),
        (13, 4),
    ];

    fn effect(starts: u64) -> Effect {
        Effect {
            starts: Duration::from_millis(starts),
            button: Some(Rect {
                x: 0.0,
                y: 0.0,
                width: 0.4,
                height: 1.0,
            }),
        }
    }

    /// Shows pictures at given moments and returns how long it was waited.
    async fn waited(
        pictures: Vec<(u64, Vec<(usize, usize)>)>,
        starts: u64,
        motion: Motion,
    ) -> u128 {
        let before: Picture = Arc::new(picture(&[]));
        let (sender, receiver) = watch::channel(before.clone());
        tokio::spawn(async move {
            let started = Instant::now();
            for (at, white) in pictures {
                sleep_until(started + Duration::from_millis(at)).await;
                sender.send_replace(Arc::new(picture(&white)));
            }
            // The screen goes on being there.
            tokio::time::sleep(Duration::from_secs(5)).await;
            drop(sender);
        });
        let ignored = Ignored {
            ours: Vec::new(),
            motion,
        };
        let started = Instant::now();
        let settling = Settling::new(receiver, Vec::new());
        settling.wait(before, effect(starts), ignored).await;
        started.elapsed().as_millis()
    }

    #[tokio::test]
    async fn returns_once_the_effect_is_over() {
        let took = waited(vec![(60, WHOLE_MENU.to_vec())], 500, Motion::default()).await;
        assert!((200..330).contains(&took), "{took} ms");
        // Nothing happens at all.
        let took = waited(Vec::new(), 300, Motion::default()).await;
        assert!((295..400).contains(&took), "{took} ms");
    }

    #[tokio::test]
    async fn waits_for_more_when_only_the_button_changed() {
        let hover: Vec<_> = (1..7).map(|column| (column, 5)).collect();
        let took = waited(vec![(30, hover.clone())], 450, Motion::default()).await;
        assert!((440..560).contains(&took), "{took} ms");
        let all = [hover.clone(), WHOLE_MENU.to_vec()].concat();
        let took = waited(vec![(30, hover), (300, all)], 450, Motion::default()).await;
        assert!((440..600).contains(&took), "{took} ms");
    }

    #[tokio::test]
    async fn does_not_wait_for_a_video() {
        let frame = |n: usize| {
            vec![
                (10 + n % 6, 2 + n % 4),
                (15 - n % 6, 5),
                (12, 2 + n % 4),
                (10, 2),
                (15, 6),
                (11 + n % 3, 6),
            ]
        };
        let earlier: Vec<Picture> = (0..8).map(|n| Arc::new(picture(&frame(n)))).collect();
        let motion = Motion::learn(earlier, Vec::new()).await;
        let playing: Vec<_> = (0..20).map(|n| (n as u64 * 70, frame(n))).collect();
        let took = waited(playing.clone(), 300, motion).await;
        assert!((290..420).contains(&took), "{took} ms");
        let took = waited(playing, 300, Motion::default()).await;
        assert!(took >= 1190, "{took} ms without knowing about it");
    }
}
