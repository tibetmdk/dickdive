//! Finds the right one among buttons of the same name, as they are in the rows of
//! a list. In a picture they all look alike, but the page knows their rows.

use super::choose::distance;
use super::likeness::{is_kind, is_same_word};
use crate::browser::Target;
use crate::command::{fold, words_of};

/// Shorter words are in too many rows.
const TELLING: usize = 3;

/// The target itself, or the one of the same name in the row that `about` speaks
/// of. That is what the model says about the click.
pub fn in_right_row<'a>(targets: &'a [Target], chosen: &'a Target, about: &str) -> &'a Target {
    let about = fold(about);
    let name = fold(&chosen.name);
    let own = words_of(&name);
    let wanted: Vec<&str> = words_of(&about)
        .into_iter()
        .filter(|word| word.chars().count() >= TELLING && !is_kind(word))
        .filter(|word| !own.iter().any(|it| is_same_word(it, word)))
        .collect();
    let count = |target: &Target| {
        let row = fold(&target.row);
        let row = words_of(&row);
        let is_there = |word: &&&str| row.iter().any(|it| is_same_word(it, word));
        wanted.iter().filter(is_there).count()
    };
    let same = targets.iter().filter(|it| fold(&it.name) == name);
    let most = same.clone().map(count).max().unwrap_or_default();
    if most <= count(chosen) {
        return chosen;
    }
    let mut best = same.filter(|it| count(it) == most);
    let first = best.next().unwrap_or(chosen);
    // Two rows that fit as well as each other tell nothing.
    match best.all(|other| other.row == first.row) {
        true => first,
        false => chosen,
    }
}

/// The smallest thing at a place.
pub fn at_place(targets: &[Target], at: (f64, f64)) -> Option<&Target> {
    let size = |target: &Target| target.area.width * target.area.height;
    targets
        .iter()
        .filter(|target| distance(target.area, at) == 0.0)
        .min_by(|a, b| size(a).total_cmp(&size(b)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Rect;

    fn button(name: &str, y: f64, row: &str) -> Target {
        Target {
            name: name.to_owned(),
            area: Rect {
                x: 1240.0,
                y,
                width: 26.0,
                height: 24.0,
            },
            track: None,
            row: row.to_owned(),
            list: false,
        }
    }

    fn letters() -> Vec<Target> {
        vec![
            button("Sil", 233.0, "Zeynep Demir Yarınki buluşma"),
            button("Sil", 284.0, "Banka Kartınız için kampanya"),
            button("Sil", 335.0, "Mehmet Usta Musluk tamiri"),
            button("Arşivle", 335.0, "Mehmet Usta Musluk tamiri"),
        ]
    }

    #[test]
    fn goes_to_the_row_that_was_meant() {
        let letters = letters();
        let row = |about: &str| in_right_row(&letters, &letters[0], about).area.y;
        assert_eq!(row("Sil Banka e-postası silinir"), 284.0);
        assert_eq!(row("Mehmet Usta'nın postasını sil"), 335.0);
        assert_eq!(row("Zeynep Demir'in postası silinir"), 233.0);
    }

    #[test]
    fn stays_when_the_rows_tell_nothing() {
        let mut letters = letters();
        let stays = |letters: &[Target], about: &str| {
            in_right_row(letters, &letters[0], about).area.y == 233.0
        };
        assert!(stays(&letters, "Sil düğmesi"));
        assert!(stays(&letters, "İlk posta silinir"));
        letters.push(button("Sil", 386.0, "Banka Hesap özeti"));
        assert!(stays(&letters, "Banka postası silinir"));
        assert!(!stays(&letters, "Banka hesap özeti silinir"));
    }
}
