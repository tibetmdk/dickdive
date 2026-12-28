//! Tells the model what the windows are that it sees. It takes one it does not
//! know for another application that looks alike, and opens or closes that.

use super::desk::call;
use super::watch::Watch;
use crate::shell::{Hand, OpenWindow, Standing, WorkScreen};

impl Watch {
    /// Keeps the model up to date while nothing goes on. It must not be
    /// disturbed while it thinks or the person speaks.
    pub(super) async fn keep_windows_told(&mut self) {
        let is_idle = !self.queue.is_busy() && self.talk.request.trim().is_empty();
        if is_idle && self.loud == 0 {
            self.tell_windows().await;
        }
    }

    /// Lists the windows, unless the model knows them already.
    pub(super) async fn tell_windows(&mut self) {
        let hand = self.doer.hand.clone();
        let (Ok(windows), Ok(screens)) = (hand.windows().await, hand.screens().await) else {
            return;
        };
        let list = list(&windows, &screens);
        if self.windows != list {
            self.link.mention(&list);
            self.windows = list;
        }
    }
}

/// What is in the picture of a screen that the model is about to see.
pub async fn in_picture(hand: &Hand, screen: &WorkScreen) -> Option<String> {
    let windows = hand.windows().await.ok()?;
    Some(in_front(&windows, &screen.name))
}

fn list(windows: &[OpenWindow], screens: &[WorkScreen]) -> String {
    if windows.is_empty() {
        return "Şu an açık pencere yok.".to_owned();
    }
    let names: Vec<String> = windows
        .iter()
        .map(|window| {
            let standing = match window.standing {
                Standing::Front => "önde",
                Standing::Behind => "arkada",
                Standing::Minimized => "simge durumunda",
            };
            let screen = screens.iter().find(|it| it.name == window.screen);
            match screen.filter(|_| screens.len() > 1) {
                Some(screen) => {
                    format!(
                        "- {}: {}, {standing}",
                        called(window),
                        call(screen, screens)
                    )
                }
                None => format!("- {}: {standing}", called(window)),
            }
        })
        .collect();
    format!(
        "Şu an açık pencereler:\n{}\nKişi bunları adıyla, adının yanlış duyulmuş hâliyle ya da ne işe yaradığıyla anabilir. Listedekini kastediyorsa benzeyen başka bir uygulamayı açma.",
        names.join("\n")
    )
}

fn in_front(windows: &[OpenWindow], screen: &str) -> String {
    let front = windows
        .iter()
        .find(|it| it.screen == screen && it.standing == Standing::Front);
    match front {
        Some(window) => format!("Görüntüde önde olan pencere: {}.", called(window)),
        None => "Görüntüdeki ekranda açık pencere yok, yalnızca masaüstü var.".to_owned(),
    }
}

fn called(window: &OpenWindow) -> String {
    match window.about.trim() {
        "" => window.app.clone(),
        about => format!("{} ({})", window.app, about.trim_end_matches('.')),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Rect;

    #[test]
    fn says_what_the_windows_are() {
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
        let window = |app: &str, about: &str, screen: &str, standing| OpenWindow {
            app: app.to_owned(),
            about: about.to_owned(),
            screen: screen.to_owned(),
            standing,
        };
        let desk = [screen("MSI", 1920.0), screen("LG", 0.0)];
        let windows = [
            window("Shellroom", "Terminal", "MSI", Standing::Front),
            window("Brave", "", "MSI", Standing::Behind),
        ];
        let told = list(&windows, &desk);
        assert!(
            told.contains("- Shellroom (Terminal): sağ ekran (MSI, ana ekran), önde\n- Brave: sağ ekran (MSI, ana ekran), arkada"),
            "{told}"
        );
        assert!(list(&windows, &desk[..1]).contains("- Brave: arkada"));
        assert!(in_front(&windows, "MSI").contains("Shellroom"));
        assert!(in_front(&windows, "LG").contains("yalnızca masaüstü"));
    }
}
