//! What can be expected to happen on the screen after a deed, and how soon.

use std::time::Duration;

use super::doer::Doer;
use crate::browser::Rect;
use crate::live::{Deed, Point};
use crate::senses::Effect;

/// They make something load or go away.
const LOADING: [&str; 10] = [
    "enter",
    "return",
    "f5",
    "ctrl+r",
    "alt+left",
    "alt+right",
    "ctrl+w",
    "ctrl+t",
    "ctrl+shift+t",
    "alt+f4",
];

/// The part around a click that may only answer to the pointer, to each side.
const BUTTON: (f64, f64) = (110.0, 45.0);

/// The keys that a deed presses, when it is some of those.
pub fn loading_keys(deed: &Deed) -> Option<String> {
    let Deed::Press { keys, .. } = deed else {
        return None;
    };
    let keys = keys.join("+");
    LOADING.contains(&keys.as_str()).then_some(keys)
}

/// How long it may take until something happens. It is over sooner when it does.
fn starts(deed: &Deed) -> Duration {
    Duration::from_millis(match deed {
        deed if loading_keys(deed).is_some() => 700,
        Deed::Click { .. } | Deed::Aim { .. } => 500,
        Deed::Drag { .. }
        | Deed::Sketch { .. }
        | Deed::Scroll { .. }
        | Deed::Type { .. }
        | Deed::Press { .. } => 300,
        Deed::FindWords { .. }
        | Deed::SetSlider { .. }
        | Deed::OpenApp { .. }
        | Deed::MoveApp { .. }
        | Deed::CloseApp { .. }
        | Deed::Fill { .. }
        | Deed::OpenAddress { .. } => 200,
        // Their effect is not on the screen, or it was already waited for.
        Deed::SetSystem { .. } | Deed::SetMedia { .. } | Deed::Frame { .. } => 100,
        Deed::OtherScreen { .. } | Deed::Wait { .. } | Deed::Finish { .. } => 0,
    })
}

impl Doer {
    /// `spot` is where was clicked.
    pub(super) fn effect_of(&self, deed: &Deed, spot: Option<Point>) -> Effect {
        let is_click = matches!(deed, Deed::Click { .. });
        let button = spot.filter(|_| is_click).map(|(x, y)| {
            self.in_picture(Rect {
                x: x - BUTTON.0,
                y: y - BUTTON.1,
                width: 2.0 * BUTTON.0,
                height: 2.0 * BUTTON.1,
            })
        });
        Effect {
            starts: starts(deed),
            button,
        }
    }

    /// Where the pointer is after something else than a click.
    pub(super) fn leaves_pointer_at(&self, deed: &Deed) -> Option<Point> {
        match deed {
            Deed::Scroll { at, .. } | Deed::Drag { to: at, .. } => Some(self.on_screen(*at)),
            Deed::Sketch { area, parts, .. } => self.pen_leaves_at(*area, parts),
            _ => None,
        }
    }

    /// A part of the screen as fractions of its picture.
    pub(super) fn in_picture(&self, area: Rect) -> Rect {
        let screen = self.screen.area;
        Rect {
            x: (area.x - screen.x) / screen.width,
            y: (area.y - screen.y) / screen.height,
            width: area.width / screen.width,
            height: area.height / screen.height,
        }
    }
}
