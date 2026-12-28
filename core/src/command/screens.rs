//! Decides which of several screens is looked at. Every request begins on the
//! main one: where the person last clicked says little about what they mean.

use anyhow::{Context, Result, ensure};

use super::doer::Doer;
use super::matching::fold;
use crate::browser::Rect;
use crate::live::Deed;
use crate::shell::{BROWSER_CLASS, WorkScreen};

/// How people speak of another screen than the one in front of them.
const ELSEWHERE: [&str; 11] = [
    "monitor",
    "ekranlar",
    "oteki",
    "obur",
    "diger",
    "ikinci",
    "yandaki",
    "sagda",
    "solda",
    "sag ekran",
    "sol ekran",
];

const NOT_WANTED: &str = "kişi öteki ekrandan söz etmedi, bu ekranda kal. Aradığın bir uygulamaysa open_app ile öne getir, başka bir şeyse burada olmadığını finish ile söyle";
const NO_WINDOW: &str = "görünen ekranda açık bir pencere yok, önce open_app ile uygulamayı aç";

#[derive(Debug, Clone)]
pub struct Screens {
    main: String,
    /// Where the work is.
    work: WorkScreen,
    /// Only looked at, until the request is over.
    glance: Option<WorkScreen>,
}

impl Screens {
    pub fn new(main: WorkScreen) -> Self {
        Self {
            main: main.name.clone(),
            work: main,
            glance: None,
        }
    }

    pub fn seen(&self) -> &WorkScreen {
        self.glance.as_ref().unwrap_or(&self.work)
    }

    /// The next request is about the screen with the work again.
    pub fn look_back(&mut self) {
        self.glance = None;
    }

    /// The other screen could not be shown, so this one is still what is seen.
    pub fn stay_with(&mut self, seen: WorkScreen) {
        self.move_to(seen);
    }

    fn move_to(&mut self, work: WorkScreen) {
        *self = Self {
            main: std::mem::take(&mut self.main),
            work,
            glance: None,
        };
    }
}

/// Tells the model what it sees, and what it does not. The main screen is first.
pub fn introduce(screens: &[WorkScreen]) -> Option<String> {
    let (main, others) = screens.split_first().filter(|(_, it)| !it.is_empty())?;
    let others: Vec<String> = others
        .iter()
        .map(|it| format!("{} ({})", it.title, side(it.area, main.area)))
        .collect();
    Some(format!(
        "Görüntüde kişinin ana ekranı var: {}. Şu an görünmeyen: {}. İstekler ana ekranla ilgilidir; öteki ekrana yalnızca kişi ondan söz ederse other_screen ile bak. Bir uygulama görüntüde yoksa open_app ile öne getir, öteki ekrandaysa görüntü oraya geçer. Hangi ekranı gördüğün sorulursa adını söyle.",
        main.title,
        others.join(", ")
    ))
}

/// Where a screen is, seen from another one.
fn side(area: Rect, from: Rect) -> &'static str {
    if area.x >= from.x + from.width {
        "sağda"
    } else if area.x + area.width <= from.x {
        "solda"
    } else if area.y < from.y {
        "üstte"
    } else {
        "altta"
    }
}

fn speaks_of_another(request: &str) -> bool {
    let request = format!(" {}", fold(request));
    ELSEWHERE
        .iter()
        .any(|it| request.contains(&format!(" {it}")))
}

impl Doer {
    /// Returns why the model should not look away from the main screen.
    pub(super) fn object_to_leaving(&self, deed: &Deed, request: &str) -> Option<String> {
        let is_on_main = self.screen.name == self.screens.lock().unwrap().main;
        let is_unasked =
            matches!(deed, Deed::OtherScreen) && is_on_main && !speaks_of_another(request);
        is_unasked.then(|| NOT_WANTED.to_owned())
    }

    /// Makes sure that keys go to the screen that is looked at. The person may
    /// have clicked into a chat on another one before.
    pub(super) async fn take_keyboard(&self, deed: &Deed) -> Result<()> {
        if let Deed::Type { .. } | Deed::Press { .. } | Deed::Fill { .. } | Deed::FindWords { .. } =
            deed
        {
            let is_there = self.hand.focus_screen(&self.screen.name).await?;
            ensure!(is_there, NO_WINDOW);
        }
        Ok(())
    }

    /// Goes along when a deed has taken the work to another screen, and says so.
    /// `before` is where the window in front was.
    pub(super) async fn go_along(&self, deed: &Deed, before: Option<WorkScreen>) -> Option<String> {
        let now = match deed {
            // A page may open in a window that is not in front.
            Deed::OpenAddress { .. } => self.browser_screen().await,
            _ => self.hand.work_screen().await,
        };
        let (now, before) = (now.ok()?, before?);
        let has_opened = matches!(
            deed,
            Deed::OpenApp { .. } | Deed::MoveApp { .. } | Deed::OpenAddress { .. }
        );
        if !has_opened && now.name == before.name {
            return None;
        }
        let is_elsewhere = now.name != self.screen.name;
        let told = format!("Görüntü artık {} ekranından geliyor", now.title);
        self.screens.lock().unwrap().move_to(now);
        is_elsewhere.then_some(told)
    }

    async fn browser_screen(&self) -> Result<WorkScreen> {
        let window = self.hand.window_area(BROWSER_CLASS).await?;
        let (x, y) = (
            window.x + window.width / 2.0,
            window.y + window.height / 2.0,
        );
        let is_on = |area: Rect| {
            (area.x..area.x + area.width).contains(&x)
                && (area.y..area.y + area.height).contains(&y)
        };
        let mut screens = self.hand.screens().await?.into_iter();
        let screen = screens.find(|it| is_on(it.area));
        screen.context("Brave'in ekranı bulunamadı")
    }

    /// Turns to the next screen. The sight follows once this is done.
    pub(super) async fn look_elsewhere(&self) -> Result<String> {
        let screens = self.hand.screens().await?;
        ensure!(screens.len() > 1, "yalnızca bu ekran var");
        let now = screens.iter().position(|it| it.name == self.screen.name);
        let next = now.map_or(0, |now| (now + 1) % screens.len());
        let screen = screens[next].clone();
        let told = format!("öteki ekran gösteriliyor: {}", screen.title);
        self.screens.lock().unwrap().glance = Some(screen);
        Ok(told)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(title: &str, x: f64, y: f64) -> WorkScreen {
        let area = Rect {
            x,
            y,
            width: 1920.0,
            height: 1080.0,
        };
        let (name, title) = (title.to_lowercase(), title.to_owned());
        WorkScreen {
            name,
            title,
            area,
            orb: area,
        }
    }

    #[test]
    fn says_which_screen_is_seen_and_where_the_others_are() {
        let desk = [
            screen("MSI", 1920.0, 0.0),
            screen("ASUS", 3840.0, 0.0),
            screen("LG", 0.0, 0.0),
        ];
        let told = introduce(&desk).unwrap();
        assert!(told.contains("ana ekranı var: MSI. Şu an görünmeyen: ASUS (sağda), LG (solda)."));
        assert!(introduce(&desk[..1]).is_none());
    }

    #[test]
    fn hears_when_another_screen_is_meant() {
        for request in [
            "Öteki ekranda ne var?",
            "sağdaki monitöre bak",
            "Hangi monitörü görüyorsun?",
            "sağ ekrandaki pencereyi kapat",
        ] {
            assert!(speaks_of_another(request), "{request}");
        }
        for request in ["Bu ekranda ne var?", "Beni sağırlaştır", "tam ekran yap"] {
            assert!(!speaks_of_another(request), "{request}");
        }
    }

    #[test]
    fn comes_back_from_a_glance_but_stays_with_the_work() {
        let mut screens = Screens::new(screen("MSI", 0.0, 0.0));
        screens.glance = Some(screen("ASUS", 1920.0, 0.0));
        assert_eq!(screens.seen().title, "ASUS");
        screens.look_back();
        assert_eq!(screens.seen().title, "MSI");
        screens.move_to(screen("ASUS", 1920.0, 0.0));
        screens.look_back();
        assert_eq!(screens.seen().title, "ASUS");
    }
}
