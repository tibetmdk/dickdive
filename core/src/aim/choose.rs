//! Decides which of the things around a place was meant.

use super::likeness::{ALIKE, likeness};
use crate::browser::{Rect, Target};
use crate::command::fold;

type Spot = (f64, f64);

/// Something meant by its name may be this far from where it was thought to be.
const REACH: f64 = 60.0;
/// The same words, whatever kind of thing it is called besides.
const SAME: f64 = 0.95;
/// The very name, when nothing else around has it, counts from further away.
const FAR: f64 = 600.0;
/// Without a name to go by, only a near miss is put right.
const NEAR_MISS: f64 = 10.0;
/// Larger things are clicked where the model wants, because it may matter there.
const SMALL: f64 = 130.0;
/// How far inside the edge of something large a click has to be.
const MARGIN: f64 = 4.0;
/// A slider is long and thin, and often its end is what was aimed at.
const SLIDER_REACH: f64 = 120.0;

/// The thing that was meant, or nothing when that is not clear.
pub fn choose<'a>(targets: &'a [Target], at: Spot, what: &str) -> Option<&'a Target> {
    let inside = targets
        .iter()
        .filter(|target| distance(target.area, at) == 0.0)
        .min_by(|a, b| size(a).total_cmp(&size(b)));
    if inside.is_some_and(|inside| is_called(inside, what)) {
        return inside;
    }
    let by_name = targets
        .iter()
        .map(|target| (target, likeness(what, &target.name)))
        .filter(|(target, likeness)| *likeness >= ALIKE && distance(target.area, at) <= REACH)
        .min_by(|(a, how_a), (b, how_b)| {
            let nearer = distance(a.area, at).total_cmp(&distance(b.area, at));
            how_b.total_cmp(how_a).then(nearer)
        })
        .map(|(target, _)| target);
    by_name
        .or_else(|| the_only(targets, at, what))
        .or(inside)
        .or_else(|| nearest(targets, at))
}

/// The one thing around that is called exactly like that.
fn the_only<'a>(targets: &'a [Target], at: Spot, what: &str) -> Option<&'a Target> {
    let mut same = targets
        .iter()
        .filter(|it| likeness(what, &it.name) >= SAME && distance(it.area, at) <= FAR);
    let only = same.next()?;
    same.all(|other| contains(other.area, only.area) || contains(only.area, other.area))
        .then_some(only)
}

/// Whether knowing this is enough to hit something small. A picture or a map
/// knows its own place, but not that of what is drawn in it. Something small by
/// another name may be the neighbour, or the same thing in another language.
pub fn pins_down(target: &Target, what: &str) -> bool {
    let is_nameless = is_small(target.area) && target.name.trim().is_empty();
    is_nameless || target.track.is_some() || is_called(target, what)
}

pub fn is_called(target: &Target, what: &str) -> bool {
    likeness(what, &target.name) >= ALIKE
}

/// Whether nothing else near the place goes by the same name, like the buttons
/// in the rows of a list do. Something in or around it is part of it.
pub fn is_unmistakable(targets: &[Target], target: &Target, at: Spot) -> bool {
    let name = fold(&target.name);
    targets
        .iter()
        .filter(|other| fold(&other.name) == name && distance(other.area, at) <= 2.0 * REACH)
        .all(|other| contains(other.area, target.area) || contains(target.area, other.area))
}

fn contains(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

/// The only small thing right next to the place.
fn nearest(targets: &[Target], at: Spot) -> Option<&Target> {
    let mut near = targets
        .iter()
        .filter(|target| is_small(target.area) && distance(target.area, at) <= NEAR_MISS);
    near.next().filter(|_| near.next().is_none())
}

/// The slider that was meant.
pub fn choose_slider<'a>(targets: &'a [Target], at: Spot, what: &str) -> Option<&'a Target> {
    targets
        .iter()
        .filter(|target| target.track.is_some() && distance(target.area, at) <= SLIDER_REACH)
        .min_by(|a, b| {
            let cost = |target: &Target| {
                distance(target.area, at) - 60.0 * likeness(what, &target.name).min(1.0)
            };
            cost(a).total_cmp(&cost(b))
        })
}

/// Where to click on something: in the middle of small things.
pub fn spot_on(target: &Target, at: Spot) -> Spot {
    let Rect {
        x,
        y,
        width,
        height,
    } = target.area;
    let along = |start: f64, length: f64, wanted: f64, is_exact: bool| match is_exact {
        true => start + length / 2.0,
        false => {
            let margin = MARGIN.min(length / 2.0);
            wanted.clamp(start + margin, start + length - margin)
        }
    };
    // Where on a slider it is clicked is what the click is about.
    let is_slider = target.track.is_some();
    let is_exact = is_small(target.area) && !is_slider;
    (
        along(x, width, at.0, is_exact),
        along(y, height, at.1, is_exact || is_slider && height < width),
    )
}

pub fn is_small(area: Rect) -> bool {
    area.width <= SMALL && area.height <= SMALL
}

fn size(target: &Target) -> f64 {
    target.area.width * target.area.height
}

pub fn distance(area: Rect, (x, y): Spot) -> f64 {
    let past = |start: f64, length: f64, at: f64| (start - at).max(at - start - length).max(0.0);
    past(area.x, area.width, x).hypot(past(area.y, area.height, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Track;

    fn target(name: &str, x: f64, y: f64, width: f64, height: f64) -> Target {
        let area = Rect {
            x,
            y,
            width,
            height,
        };
        Target {
            name: name.into(),
            area,
            track: None,
            row: String::new(),
            list: false,
        }
    }

    fn sound_menu() -> [Target; 4] {
        let track = Some(Track {
            value: 0.5,
            inset: 8.0,
        });
        [
            target("", 0.0, 0.0, 300.0, 40.0),
            target("Mute", 0.0, 0.0, 40.0, 40.0),
            Target {
                track,
                ..target("Volume", 45.0, 10.0, 210.0, 20.0)
            },
            target("Sound Output", 260.0, 0.0, 40.0, 40.0),
        ]
    }

    #[test]
    fn follows_the_name_to_the_neighbour() {
        let buttons = [
            target("Geri", 0.0, 0.0, 30.0, 30.0),
            target("Ayarlar", 35.0, 0.0, 30.0, 30.0),
        ];
        let chosen = choose(&buttons, (25.0, 15.0), "ayarlar düğmesi").unwrap();
        assert_eq!(chosen.name, "Ayarlar");
        assert_eq!(spot_on(chosen, (25.0, 15.0)), (50.0, 15.0));
    }

    #[test]
    fn finds_the_only_one_of_that_name_further_away() {
        // As on a calculator: the model points at the 6 and means the 7.
        let mut keys = vec![
            target("7", 0.0, 0.0, 60.0, 50.0),
            target("6", 130.0, 70.0, 60.0, 50.0),
        ];
        assert_eq!(choose(&keys, (160.0, 95.0), "7").unwrap().name, "7");
        assert_eq!(choose(&keys, (160.0, 95.0), "6").unwrap().name, "6");
        // With two of them nobody knows which one was meant.
        keys.push(target("7", 130.0, 200.0, 60.0, 50.0));
        assert_eq!(choose(&keys, (160.0, 95.0), "7").unwrap().name, "6");
    }

    #[test]
    fn stays_where_it_is_without_a_better_idea() {
        let buttons = [
            target("Geri", 0.0, 0.0, 30.0, 30.0),
            target("Ayarlar", 800.0, 0.0, 30.0, 30.0),
        ];
        assert_eq!(choose(&buttons, (5.0, 5.0), "ok").unwrap().name, "Geri");
        // Too far away, whatever it is called.
        assert!(choose(&buttons, (150.0, 15.0), "ayarlar").is_none());
        assert_eq!(choose(&buttons, (36.0, 15.0), "ok").unwrap().name, "Geri");
    }

    #[test]
    fn keeps_the_place_on_large_things() {
        let field = target("Mesaj", 0.0, 0.0, 600.0, 300.0);
        assert_eq!(spot_on(&field, (500.0, 299.0)), (500.0, 296.0));
    }

    #[test]
    fn finds_the_slider_and_not_the_arrow_beside_it() {
        let menu = sound_menu();
        let slider = choose_slider(&menu, (275.0, 20.0), "ses çubuğu").unwrap();
        assert_eq!(slider.name, "Volume");
        assert_eq!(spot_on(slider, (250.0, 12.0)), (250.0, 20.0));
    }

    #[test]
    fn a_large_surface_does_not_pin_down_what_is_on_it() {
        let map = target("Harita", 0.0, 0.0, 600.0, 300.0);
        assert!(!pins_down(&map, "kırmızı nokta"));
        assert!(pins_down(&map, "harita"));
        assert!(pins_down(&target("", 0.0, 0.0, 20.0, 20.0), "nokta"));
        // As it really happened on YouTube.
        let translate = target("Türkçe diline çevir", 40.0, 555.0, 110.0, 18.0);
        assert!(!pins_down(&translate, "Like comment by @emilio"));
    }

    #[test]
    fn rows_with_the_same_button_can_be_mistaken() {
        let rows = [
            target("Kaldır", 0.0, 0.0, 60.0, 30.0),
            target("Kaldır", 0.0, 40.0, 60.0, 30.0),
            target("Ekle", 0.0, 80.0, 60.0, 30.0),
            target("Ekle", 5.0, 85.0, 50.0, 20.0),
        ];
        assert!(!is_unmistakable(&rows, &rows[0], (30.0, 15.0)));
        assert!(is_unmistakable(&rows, &rows[2], (30.0, 95.0)));
    }
}
