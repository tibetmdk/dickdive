//! Tells whether something happened on the screen between two pictures.

use anyhow::Result;

use super::squares::Light;
use super::{Motion, Picture};
use crate::browser::Rect;

/// This few changed squares may be a blinking caret or where the pointer was.
pub const NEGLIGIBLE: usize = 4;

/// What changes on the screen without meaning anything.
#[derive(Debug, Clone, Default)]
pub struct Ignored {
    /// Where we draw ourselves, in fractions of the picture.
    pub ours: Vec<Rect>,
    pub motion: Motion,
}

/// Whether something happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Difference {
    Changed,
    /// Only a small part, like a digit or a caret.
    Slightly,
    Unchanged,
    /// Something did, but maybe only a video went on.
    Unclear,
}

/// Unclear when in doubt.
pub async fn compare(before: Picture, after: Picture, ignored: Ignored) -> Difference {
    if before == after {
        return Difference::Unchanged;
    }
    let work = tokio::task::spawn_blocking(move || -> Result<Difference> {
        let mut changes = Light::read(&before)?.changes(&Light::read(&after)?);
        ignored.motion.calm(&mut changes);
        for area in ignored.ours {
            changes.remove_area(area);
        }
        let all = changes.count();
        ignored.motion.calm_around(&mut changes);
        let beside_videos = changes.count();
        tracing::debug!(all, beside_videos, "squares changed");
        Ok(match (all, beside_videos) {
            (_, beside) if beside > NEGLIGIBLE => Difference::Changed,
            (all, _) if all > NEGLIGIBLE => Difference::Unclear,
            (0..=1, _) => Difference::Unchanged,
            _ => Difference::Slightly,
        })
    });
    match work.await {
        Ok(Ok(difference)) => difference,
        _ => Difference::Unclear,
    }
}

/// Looks at a single place in enlarged pictures. Says yes when in doubt.
pub async fn has_changed_at(before: Picture, after: Picture, place: Rect) -> bool {
    let work = tokio::task::spawn_blocking(move || -> Result<usize> {
        let mut changes = Light::read(&before)?.changes(&Light::read(&after)?);
        changes.keep_area(place);
        Ok(changes.count())
    });
    !matches!(work.await, Ok(Ok(0..=1)))
}
