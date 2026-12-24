//! Turns page coordinates into screen coordinates.

use crate::browser::{Page, Rect};

/// Maps a rectangle on the page to the screen, given the browser window.
///
/// Browser panels are assumed to be above the page (tabs, address bar) and to
/// its right (sidebar). Wayland does not tell pages where they are, so the
/// window itself has to come from the shell.
pub fn to_screen(page: Page, window: Rect, rect: Rect) -> Rect {
    let zoom = page.tab.zoom;
    let toolbar = (page.viewport.outer_height - page.viewport.inner_height * zoom).max(0.0);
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
    use serde_json::json;

    #[test]
    fn accounts_for_window_position_toolbar_and_zoom() {
        let page: Page = serde_json::from_value(json!({
            "viewport": { "innerWidth": 640, "innerHeight": 360, "outerWidth": 1280, "outerHeight": 800 },
            "tab": { "zoom": 2 },
        }))
        .unwrap();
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
        assert_eq!(to_screen(page, window, button), expected);
        assert_eq!(center(expected), (150.0, 185.0));
    }
}
