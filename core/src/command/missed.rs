//! Notices when a click had no effect. The model takes every click for a hit,
//! and goes on to change other things when it does not get what it expected.

use anyhow::{Result, bail};

use super::doer::{Doer, Done};
use crate::browser::Rect;
use crate::live::{Deed, Point};
use crate::senses::{Picture, has_changed};

/// After this many clicks in vain it is given up.
const MOST: u32 = 2;

/// The ring around the pointer and the pointer itself, on the screen.
const POINTER: f64 = 30.0;
/// What the bubble takes up at most, below the orb and to both sides of it.
const BUBBLE: (f64, f64) = (340.0, 420.0);

const CLICKED: &str = "tıklandı, ama ekranda bir şey değişmedi";
const LOOK: &str = "Tıklandı ama ekranda bir şey değişmedi, büyük ihtimalle ıskalandı. Bu, tıklanan yerin büyütülmüş görüntüsü. Hedef zaten istenen hâle geldiyse devam et. Gelmediyse hedefin tam ortasını aim ile ver. Yerine başka bir şeyi değiştirme.";

impl Doer {
    /// Compares the screen before and after a click on a guessed place.
    pub(super) async fn check_click(
        &self,
        click: Deed,
        spot: Point,
        before: Picture,
        after: Picture,
    ) -> Result<Done> {
        let left = self.pointer.lock().unwrap().replace(spot);
        let missed = self.missed.lock().unwrap().take();
        if has_changed(before, after, self.ours(spot, left)).await {
            return Ok(Done::Said("tıklandı, ekran değişti".to_owned()));
        }
        let Deed::Click { what, small, .. } = &click else {
            return Ok(Done::Said("yapıldı".to_owned()));
        };
        if !small {
            // Clicking into a field, for example, shows no more than a caret.
            return Ok(Done::Said(CLICKED.to_owned()));
        }
        let times = match missed {
            Some((before, times)) if before == *what => times + 1,
            _ => 1,
        };
        tracing::info!(times, "nothing changed");
        if times >= MOST {
            bail!(
                "{times} kez tıklandı, ekranda bir şey değişmedi. İstenen olmadıysa başka bir şeye dokunma, yapamadığını finish ile söyle"
            );
        }
        *self.missed.lock().unwrap() = Some((what.clone(), times));
        let ask = format!("Aranan: {what}\n{LOOK}");
        let look = self.look_closer(self.around(spot), None, &click, CLICKED, ask);
        Ok(look.await.unwrap_or(Done::Said(CLICKED.to_owned())))
    }

    /// Where the screen changes because of us, as fractions of it.
    fn ours(&self, spot: Point, left: Option<Point>) -> Vec<Rect> {
        let screen = self.screen.area;
        let pointer = |(x, y): Point| Rect {
            x: x - POINTER,
            y: y - POINTER,
            width: 2.0 * POINTER,
            height: 2.0 * POINTER,
        };
        let orb = self.screen.orb;
        let bubble = Rect {
            x: orb.x + orb.width / 2.0 - BUBBLE.0,
            y: orb.y,
            width: 2.0 * BUBBLE.0,
            height: BUBBLE.1,
        };
        let areas = [Some(pointer(spot)), left.map(pointer), Some(bubble)];
        let on_screen = |area: Rect| Rect {
            x: (area.x - screen.x) / screen.width,
            y: (area.y - screen.y) / screen.height,
            width: area.width / screen.width,
            height: area.height / screen.height,
        };
        areas.into_iter().flatten().map(on_screen).collect()
    }
}
