//! Takes windows to another screen. Left to key combinations, the model once
//! moved the window that it saw instead of the one that was meant.

use anyhow::{Context, Result, ensure};

use super::doer::Doer;
use crate::live::Side;
use crate::shell::WorkScreen;

impl Doer {
    pub(super) async fn move_app(&self, name: &str, to: Side) -> Result<String> {
        let screens = self.hand.screens().await?;
        ensure!(screens.len() > 1, "taşınacak başka ekran yok");
        let target = find(&screens, to).context("ekran bulunamadı")?;
        let moved = self.hand.move_app(name, target).await?;
        let there = self.hand.work_screen().await?;
        Ok(format!("{moved} {} ekranına taşındı", there.title))
    }
}

/// The name of the screen that is meant. An empty one is for the next from where
/// the window is, which only the desktop knows. The main screen comes first.
fn find(screens: &[WorkScreen], to: Side) -> Option<&str> {
    let from_the_left = |a: &&WorkScreen, b: &&WorkScreen| a.area.x.total_cmp(&b.area.x);
    let screen = match to {
        Side::Other => return Some(""),
        Side::Main => screens.first(),
        Side::Left => screens.iter().min_by(from_the_left),
        Side::Right => screens.iter().max_by(from_the_left),
    };
    screen.map(|it| it.name.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Rect;

    #[test]
    fn finds_the_screen_that_is_meant() {
        let screen = |name: &str, x: f64| {
            let area = Rect {
                x,
                y: 0.0,
                width: 1920.0,
                height: 1080.0,
            };
            WorkScreen {
                name: name.to_owned(),
                title: name.to_owned(),
                area,
                orb: area,
            }
        };
        let desk = [screen("DP-1", 1920.0), screen("DP-2", 0.0)];
        assert_eq!(find(&desk, Side::Main), Some("DP-1"));
        assert_eq!(find(&desk, Side::Right), Some("DP-1"));
        assert_eq!(find(&desk, Side::Left), Some("DP-2"));
        assert_eq!(find(&desk, Side::Other), Some(""));
    }
}
