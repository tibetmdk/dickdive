//! Puts frames around things, and draws pictures with the real pointer.

use std::time::Duration;

use anyhow::{Result, bail, ensure};
use kurbo::{Affine, BezPath, PathEl, flatten};
use tokio::time::sleep;

use super::doer::Doer;
use crate::browser::Rect;
use crate::live::{Part, Point};
use crate::senses::is_same;

/// The model draws on a square of this size, wherever that ends up.
const SIDE: f64 = 1000.0;
/// How far a line may be from the curve it stands for, in pixels.
const SMOOTH: f64 = 0.5;
/// The pointer moves at most this far at once.
const STRIDE: f64 = 60.0;
/// Drawing more than this would take half a minute.
const MOST_PLACES: usize = 1500;

const NOT_DRAWN: &str = "çizilmedi: ekranda hiçbir çizgi belirmedi. Görüntüye bak: tuval henüz yüklenmediyse wait ile bekle, alan yanlışsa boş tuvali ver, kalem seçili değilse seç. Olmuyorsa çizemediğini finish ile söyle";
/// Slow applications show the lines a moment later.
const BETWEEN_LOOKS: Duration = Duration::from_millis(150);
const LOOKS: u32 = 6;
/// A line is wider than the way of the pointer.
const PEN: f64 = 4.0;

/// Drawn without lifting the pointer.
type Stroke = Vec<Point>;

impl Doer {
    /// Goes by the real edges of what is meant, when somebody knows them.
    pub(super) async fn frame(&self, area: Rect, what: &str, note: &str) {
        let guess = self.area_on_screen(area);
        let known = self.finder.area_of(guess, what).await;
        tracing::info!(?guess, ?known, "framing");
        self.overlay.draw(known.unwrap_or(guess), note);
    }

    pub(super) async fn sketch(&self, area: Rect, what: &str, parts: &[Part]) -> Result<String> {
        let area = self.area_on_screen(area);
        self.check_canvas(area).await?;
        let strokes = all_strokes(parts, area);
        ensure!(!strokes.is_empty(), "çizilecek çizgi yok");
        ensure!(
            strokes.iter().map(Vec::len).sum::<usize>() <= MOST_PLACES,
            "çizim çok ayrıntılı, daha az ve daha sade parçayla ver"
        );
        let place = around(&strokes);
        let before = self.hand.closeup(place).await;
        self.hand.trace(&strokes).await?;
        if let Ok(before) = before {
            self.wait_for_lines(place, &before).await?;
        }
        let names: Vec<&str> = parts.iter().map(|part| part.name.as_str()).collect();
        Ok(format!("{what} çizildi: {}", names.join(", ")))
    }

    /// Looks without our own ring, which hides a small drawing. In the pictures of
    /// the screen everything under it is left out.
    async fn wait_for_lines(&self, place: Rect, before: &[u8]) -> Result<()> {
        for _ in 0..LOOKS {
            sleep(BETWEEN_LOOKS).await;
            if !is_same(&self.hand.closeup(place).await?, before)? {
                return Ok(());
            }
        }
        bail!(NOT_DRAWN)
    }

    /// Where the pointer is once everything is drawn.
    pub(super) fn pen_leaves_at(&self, area: Rect, parts: &[Part]) -> Option<Point> {
        let strokes = all_strokes(parts, self.area_on_screen(area));
        strokes.last()?.last().copied()
    }

    /// Outside of a window the pointer would drag whatever it gets hold of.
    async fn check_canvas(&self, area: Rect) -> Result<()> {
        let (right, bottom) = (area.x + area.width - 1.0, area.y + area.height - 1.0);
        let middle = (area.x + area.width / 2.0, area.y + area.height / 2.0);
        let Some(Some(window)) = self.owner_of(middle).await else {
            bail!("orada çizim yapılacak bir pencere yok, önce çizim uygulamasını aç");
        };
        for corner in [
            (area.x, area.y),
            (right, area.y),
            (area.x, bottom),
            (right, bottom),
        ] {
            ensure!(
                self.owner_of(corner).await == Some(Some(window)),
                "çizim alanı pencerenin dışına taşıyor, yalnızca boş tuvali ver"
            );
        }
        Ok(())
    }

    fn area_on_screen(&self, area: Rect) -> Rect {
        let (x, y) = self.on_screen((area.x, area.y));
        let screen = self.screen.area;
        Rect {
            x,
            y,
            width: area.width * screen.width,
            height: area.height * screen.height,
        }
    }
}

fn around(strokes: &[Stroke]) -> Rect {
    let (mut left, mut top) = (f64::MAX, f64::MAX);
    let (mut right, mut bottom) = (f64::MIN, f64::MIN);
    for &(x, y) in strokes.iter().flatten() {
        (left, top) = (left.min(x - PEN), top.min(y - PEN));
        (right, bottom) = (right.max(x + PEN), bottom.max(y + PEN));
    }
    Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

fn all_strokes(parts: &[Part], area: Rect) -> Vec<Stroke> {
    let strokes = parts.iter().map(|part| strokes(&part.outline, area));
    strokes.flatten().collect()
}

/// Fits the square of the model into the middle of an area, so that a circle stays
/// one. What reaches over its edge is held back there.
fn strokes(outline: &BezPath, area: Rect) -> Vec<Stroke> {
    let scale = area.width.min(area.height) / SIDE;
    let left = area.x + (area.width - SIDE * scale) / 2.0;
    let top = area.y + (area.height - SIDE * scale) / 2.0;
    let placed = Affine::translate((left, top)) * Affine::scale(scale) * outline;

    let mut strokes: Vec<Stroke> = Vec::new();
    flatten(placed, SMOOTH, |step| match step {
        PathEl::MoveTo(to) => strokes.push(vec![held_in(area, (to.x, to.y))]),
        PathEl::LineTo(to) => go_to(&mut strokes, held_in(area, (to.x, to.y))),
        PathEl::ClosePath => {
            if let Some(&start) = strokes.last().and_then(|stroke| stroke.first()) {
                go_to(&mut strokes, start);
                // What follows without a move of its own starts from there.
                strokes.push(vec![start]);
            }
        }
        // Flattened, there are no curves left.
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    strokes.retain(|stroke| stroke.len() > 1);
    strokes
}

/// Applications miss a corner that the pointer rushes past, so long ways are
/// taken in several steps.
fn go_to(strokes: &mut [Stroke], to: Point) {
    let Some(stroke) = strokes.last_mut() else {
        return;
    };
    let from = stroke[stroke.len() - 1];
    let (x, y) = (to.0 - from.0, to.1 - from.1);
    let steps = (x.hypot(y) / STRIDE).ceil().max(1.0);
    let place = |step: u32| {
        let part = f64::from(step) / steps;
        (from.0 + x * part, from.1 + y * part)
    };
    stroke.extend((1..=steps as u32).map(place));
}

fn held_in(area: Rect, (x, y): Point) -> Point {
    (
        x.clamp(area.x, area.x + area.width),
        y.clamp(area.y, area.y + area.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: Rect = Rect {
        x: 100.0,
        y: 50.0,
        width: 400.0,
        height: 200.0,
    };

    fn drawn(path: &str) -> Vec<Stroke> {
        strokes(&BezPath::from_svg(path).unwrap(), WIDE)
    }

    #[test]
    fn keeps_the_shape_in_the_middle_of_the_area() {
        let corners = drawn("M0 0 L1000 1000");
        assert_eq!(corners[0][0], (200.0, 50.0));
        assert_eq!(*corners[0].last().unwrap(), (400.0, 250.0));
    }

    #[test]
    fn closes_shapes_and_lifts_the_pointer_between_them() {
        let two = drawn("M0 0 H500 V500 Z M600 600 H700");
        assert_eq!(two.len(), 2);
        assert_eq!(two[0].first(), two[0].last());
        assert_eq!(two[1].len(), 2);
    }

    #[test]
    fn goes_along_curves_in_small_steps() {
        let circle = &drawn("M300 500 A200 200 0 1 1 700 500 A200 200 0 1 1 300 500")[0];
        assert!(circle.len() > 12, "{} places", circle.len());
        for (x, y) in circle {
            assert!(((x - 300.0).hypot(y - 150.0) - 40.0).abs() < 1.0);
        }
        let line = &drawn("M0 500 L1000 500")[0];
        assert!(line.windows(2).all(|it| it[1].0 - it[0].0 <= STRIDE));
    }

    #[test]
    fn stays_inside_the_area() {
        let far = drawn("M-5000 500 L5000 500");
        assert!(far[0].iter().all(|(x, _)| (100.0..=500.0).contains(x)));
    }
}
