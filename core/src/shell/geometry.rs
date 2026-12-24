//! Turns page coordinates into screen coordinates.

use crate::browser::{Layout, Place, Rect};

/// Maps a rectangle on the page to the screen, given the browser window.
///
/// The page is assumed to fill the bottom left of the window, so a sidebar on
/// the left is not supported yet. Wayland does not tell applications where
/// their windows are, so the window has to come from the shell.
pub fn to_screen(layout: Layout, window: Rect, rect: Rect) -> Rect {
    let Layout { zoom, height } = layout;
    let toolbar = window.height - height;
    Rect {
        x: window.x + rect.x * zoom,
        y: window.y + toolbar + rect.y * zoom,
        width: rect.width * zoom,
        height: rect.height * zoom,
    }
}

/// The other way round: which part of the page is at a place on the screen, as
/// fractions of the page. Nothing when the place is not on the page.
pub fn to_page(layout: Layout, window: Rect, (x, y): (f64, f64)) -> Option<Place> {
    let place = Place {
        x: (x - window.x) / window.width,
        y: (y - window.y - (window.height - layout.height)) / layout.height,
    };
    let inside = 0.0..=1.0;
    (inside.contains(&place.x) && inside.contains(&place.y)).then_some(place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_for_window_position_toolbar_and_zoom() {
        let layout = Layout {
            zoom: 2.0,
            height: 720.0,
        };
        let window = Rect {
            x: 100.0,
            y: 50.0,
            width: 1280.0,
            height: 800.0,
        };
        let button = Rect {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 15.0,
        };

        let expected = Rect {
            x: 120.0,
            y: 170.0,
            width: 60.0,
            height: 30.0,
        };
        assert_eq!(to_screen(layout, window, button), expected);

        let middle = to_page(layout, window, (740.0, 490.0));
        assert_eq!(middle, Some(Place { x: 0.5, y: 0.5 }));
        assert_eq!(to_page(layout, window, (740.0, 60.0)), None);
    }
}
