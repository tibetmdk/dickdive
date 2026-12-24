//! Turns page coordinates into screen coordinates.

use crate::browser::{Layout, Rect};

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

pub fn center(rect: Rect) -> (f64, f64) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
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
        assert_eq!(center(expected), (150.0, 185.0));
    }
}
