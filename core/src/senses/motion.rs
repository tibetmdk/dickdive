//! Knows what moves on the screen by itself, like a video, so that it is not
//! taken for the effect of something.

use super::Picture;
use super::squares::{Light, Squares};
use crate::browser::Rect;

/// A group of moving squares this large is a video or the like, and all of it
/// may move at any time.
const VIDEO: usize = 12;

/// Something moves by itself when it changed at least this often in the pictures
/// of the last moment. A menu that has just opened did so once or twice.
const OFTEN: usize = 3;

/// What was moving before something was done.
#[derive(Debug, Clone, Default)]
pub struct Motion {
    /// Nothing at all when the screen stood still.
    moving: Option<Squares>,
    /// The same with videos as a whole.
    around: Option<Squares>,
}

impl Motion {
    /// Learns it from the pictures of the last moment. What we draw ourselves, in
    /// fractions of the picture, does not count: the ring around the pointer is
    /// where something is clicked next.
    pub async fn learn(pictures: Vec<Picture>, ours: Vec<Rect>) -> Self {
        if pictures.len() <= OFTEN {
            return Self::default();
        }
        let work = tokio::task::spawn_blocking(move || Self::compare(&pictures, &ours));
        work.await.unwrap_or_default()
    }

    fn compare(pictures: &[Picture], ours: &[Rect]) -> Self {
        let lights = pictures.iter().filter_map(|it| Light::read(it).ok());
        let lights: Vec<Light> = lights.collect();
        let changes: Vec<Squares> = lights
            .windows(2)
            .map(|pair| pair[0].changes(&pair[1]))
            .collect();
        let moving = Squares::often(&changes, OFTEN).map(|mut moving| {
            for area in ours {
                moving.remove_area(*area);
            }
            moving.grown()
        });
        let around = moving.as_ref().map(|it| it.as_rectangles(VIDEO));
        Self { moving, around }
    }

    /// Takes out what was moving anyway.
    pub fn calm(&self, changes: &mut Squares) {
        if let Some(moving) = &self.moving {
            changes.remove(moving);
        }
    }

    /// Takes out videos as a whole as well.
    pub fn calm_around(&self, changes: &mut Squares) {
        if let Some(around) = &self.around {
            changes.remove(around);
        }
    }

    /// Whether a place, in fractions of the picture, is in something that moves.
    pub fn is_at(&self, place: (f64, f64)) -> bool {
        self.around.as_ref().is_some_and(|it| it.contains(place))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::squares::tests::picture;
    use super::*;

    #[tokio::test]
    async fn learns_where_a_video_is() {
        // The edge of a video of 6 by 5 squares flickers.
        let edge = |n: usize| {
            vec![
                (2, 2),
                (4, 2),
                (7, 2),
                (7, 4),
                (7, 6),
                (5, 6),
                (2, 6),
                (2, 4),
            ]
            .into_iter()
            .filter(move |(column, row)| (column + row + n).is_multiple_of(2))
            .collect::<Vec<_>>()
        };
        let all = |n: usize| {
            [
                edge(n),
                vec![
                    (3 + n % 2, 2),
                    (7, 3 + n % 2),
                    (5 + n % 2, 6),
                    (2, 3 + n % 2),
                ],
            ]
            .concat()
        };
        let pictures: Vec<Picture> = (0..8).map(|n| Arc::new(picture(&all(n)))).collect();
        let motion = Motion::learn(pictures.clone(), Vec::new()).await;
        assert!(motion.is_at((5.0 / 20.0, 4.5 / 10.0)));
        assert!(!motion.is_at((15.0 / 20.0, 4.5 / 10.0)));

        let [before, after] =
            [&picture(&[]), &picture(&[(4, 4), (15, 4)])].map(|it| Light::read(it).unwrap());
        let mut changes = before.changes(&after);
        motion.calm_around(&mut changes);
        assert_eq!(changes.count(), 1, "only what is beside the video counts");
        let ours = Rect {
            x: 0.0,
            y: 0.0,
            width: 0.5,
            height: 1.0,
        };
        let motion = Motion::learn(pictures, vec![ours]).await;
        assert!(!motion.is_at((5.0 / 20.0, 4.5 / 10.0)), "we drew that");
    }

    #[tokio::test]
    async fn a_menu_that_opened_a_moment_ago_does_not_move() {
        let menu: Vec<_> = (2..8)
            .flat_map(|column| (2..7).map(move |row| (column, row)))
            .collect();
        let half = menu[..15].to_vec();
        let pictures: Vec<Picture> = [vec![], half, menu.clone(), menu.clone(), menu]
            .iter()
            .map(|white| Arc::new(picture(white)))
            .collect();
        let motion = Motion::learn(pictures, Vec::new()).await;
        assert!(!motion.is_at((5.0 / 20.0, 4.5 / 10.0)));
    }
}
