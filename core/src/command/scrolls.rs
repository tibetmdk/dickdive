//! Notices when scrolling leads nowhere.

use super::repetition::scrolls_wanted;

/// Whoever scrolls down, up and down again has not found what they look for.
const MOST_TURNS: usize = 2;

const BACK_AND_FORTH: &str = "kaydırılmadı: yukarı aşağı gidip geliyorsun. Aradığını Brave'de find_on_page ile ara; adı farklıysa sayfadaki düğmeleri sana söyler. Başka uygulamadaysan görüntüye dikkatle bak";
const FAR_ENOUGH: &str = "zaten kaydırıldı, bu kadar yeter. finish'i çağır";

/// What was scrolled for the current request.
#[derive(Default)]
pub struct Scrolls {
    count: usize,
    is_down: Option<bool>,
    turns: usize,
}

impl Scrolls {
    /// Returns why it is better not to scroll once more.
    pub fn refuse(&mut self, down: bool, request: &str) -> Option<&'static str> {
        self.count += 1;
        let has_turned = self.is_down.replace(down).is_some_and(|it| it != down);
        self.turns += usize::from(has_turned);
        if self.turns >= MOST_TURNS {
            self.turns = 0;
            return Some(BACK_AND_FORTH);
        }
        (self.count > scrolls_wanted(request)?).then_some(FAR_ENOUGH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_as_often_as_was_said() {
        let count = |request: &str| {
            let mut scrolls = Scrolls::default();
            let went = (0..5).filter(|_| scrolls.refuse(true, request).is_none());
            went.count()
        };
        for (request, expected) in [
            ("Biraz daha.", 1),
            ("Biraz daha.Biraz daha.", 2),
            ("Aşağı kaydır biraz.", 1),
            ("fiyatını bul", 5),
        ] {
            assert_eq!(count(request), expected, "{request}");
        }
    }

    #[test]
    fn does_not_go_up_and_down_for_ever() {
        let mut scrolls = Scrolls::default();
        let went = [true, true, false, true, true, false, true]
            .map(|down| scrolls.refuse(down, "cevap yaz").is_none());
        assert_eq!(went, [true, true, true, false, true, true, false]);
    }
}
