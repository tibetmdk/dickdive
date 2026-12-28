//! Decides which deeds on the screen need the person's word first. The model has
//! no say in this, because what is on the screen could talk it into something.

use super::click::question_about_click;
use super::matching::fold;
use super::risk::{is_risky_address, question_at};
use crate::browser::Focus;
use crate::live::{Deed, Point};
use crate::shell::{BROWSER_CLASS, FrontWindow};

const TERMINALS: [&str; 9] = [
    "terminal",
    "ptyxis",
    "console",
    "konsole",
    "kitty",
    "alacritty",
    "ghostty",
    "wezterm",
    "xterm",
];

/// Applications where Enter never sends anything to anybody.
const PRIVATE_APPS: [&str; 6] = [
    "gnome-shell",
    "calculator",
    "texteditor",
    "gedit",
    "settings",
    "nautilus",
];

/// Combinations that only move around or select, whatever the model calls them.
const HARMLESS_KEYS: [&str; 22] = [
    "ctrl+a",
    "ctrl+c",
    "ctrl+f",
    "ctrl+l",
    "ctrl+t",
    "ctrl+n",
    "ctrl+z",
    "ctrl+tab",
    "ctrl+shift+tab",
    "alt+tab",
    "super",
    "escape",
    "esc",
    "tab",
    "shift+tab",
    "up",
    "down",
    "left",
    "right",
    "pageup",
    "pagedown",
    "backspace",
];

/// What is known about the place where a deed will land.
#[derive(Debug, Default)]
pub struct Surroundings {
    pub front: FrontWindow,
    /// What the keyboard goes to, when that is in Brave.
    pub focus: Option<Focus>,
    /// The name Brave gives to what is about to be clicked.
    pub found: Option<String>,
    /// What else is written in its row.
    pub row: String,
    /// Where that is on the screen.
    pub spot: Option<Point>,
    /// Brave knows of nothing operable there.
    pub is_nowhere: bool,
    /// What was typed last and not sent yet.
    pub typed: Option<String>,
}

impl Surroundings {
    /// Passwords are only ever typed by the person.
    pub fn wants_password(&self) -> bool {
        self.front.wants_password || self.focus.is_some_and(|focus| focus.password)
    }

    /// Whether what has the keyboard is surely no field.
    pub fn takes_no_text(&self) -> bool {
        let focus = self.focus.filter(|focus| focus.on_page);
        focus.is_some_and(|focus| focus.takes_text == Some(false))
    }

    pub fn in_browser(&self) -> bool {
        self.front.class == BROWSER_CLASS
    }

    fn in_terminal(&self) -> bool {
        TERMINALS.iter().any(|name| self.front.class.contains(name))
    }
}

/// Returns the question to ask when a deed may be hard to undo.
pub fn question(deed: &Deed, place: &Surroundings) -> Option<String> {
    match deed {
        Deed::Click { what, effect, .. } => {
            question_about_click(what, effect.as_deref(), place.found.as_deref())
        }
        Deed::SetSlider { what, .. } => question_at(what, place.found.as_deref()),
        Deed::Drag { what, .. } | Deed::Sketch { what, .. } => question_at(what, None),
        Deed::Type { text, .. } => (place.in_terminal() && text.contains(['\n', '\r']))
            .then(|| format!("Terminalde şu komutlar çalıştırılsın mı? {text}")),
        Deed::Press { keys, effect } => question_about_keys(keys, effect, place),
        Deed::OpenAddress { address } => {
            is_risky_address(address).then(|| format!("Şu adres açılsın mı? {address}"))
        }
        Deed::Scroll { .. }
        | Deed::Aim { .. }
        | Deed::SetSystem { .. }
        | Deed::SetMedia { .. }
        | Deed::OpenApp { .. }
        | Deed::CloseApp { .. }
        | Deed::OtherScreen { .. }
        | Deed::FindWords { .. }
        | Deed::Fill { .. }
        | Deed::Frame { .. }
        | Deed::Wait { .. }
        | Deed::MoveApp { .. }
        | Deed::Finish { .. } => None,
    }
}

fn question_about_keys(keys: &[String], effect: &str, place: &Surroundings) -> Option<String> {
    let has = |names: &[&str]| keys.iter().any(|key| names.contains(&key.as_str()));
    if has(&["enter", "return"]) {
        return question_about_enter(effect, place);
    }
    let combination = keys.join("+");
    if HARMLESS_KEYS.contains(&combination.as_str()) {
        return None;
    }
    // Deletes files in a file manager and only letters in a text.
    let deletes = has(&["delete", "del"]) && !place.in_browser();
    (deletes || question_at(effect, None).is_some())
        .then(|| format!("{combination} tuşuna basılsın mı? ({effect})"))
}

/// Enter sends messages and runs commands, so it only goes through unasked where
/// it is known to do neither.
fn question_about_enter(effect: &str, place: &Surroundings) -> Option<String> {
    let ask = |text: &str| Some(format!("“{text}” gönderilsin mi? ({effect})"));
    if PRIVATE_APPS
        .iter()
        .any(|name| place.front.class.contains(name))
    {
        return deletes(effect).then(|| format!("Enter'a basılsın mı? ({effect})"));
    }
    if question_at(effect, None).is_some() || place.in_terminal() {
        return ask(place.typed.as_deref().unwrap_or("Enter"));
    }
    let typed = place.typed.as_deref()?;
    if PRIVATE_APPS
        .iter()
        .any(|name| place.front.class.contains(name))
    {
        return None;
    }
    if place.in_browser() {
        match place.focus {
            Some(focus) if focus.on_page && focus.search => return None,
            // The address bar: words are searched for, addresses are opened.
            Some(focus) if !focus.on_page => {
                return (looks_like_address(typed) && is_risky_address(&with_scheme(typed)))
                    .then(|| format!("Şu adres açılsın mı? {typed}"));
            }
            _ => {}
        }
    }
    ask(typed)
}

fn deletes(effect: &str) -> bool {
    let words = fold(effect);
    let mut words = words.split_whitespace();
    words.any(|word| {
        ["sil", "kaldir", "delete", "remove"]
            .iter()
            .any(|stem| word.starts_with(stem))
    })
}

fn looks_like_address(text: &str) -> bool {
    !text.trim().contains(char::is_whitespace) && text.contains(['.', ':', '/'])
}

fn with_scheme(address: &str) -> String {
    match fold(address).contains(':') {
        true => address.to_owned(),
        false => format!("https://{}", address.trim()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::Layout;

    fn place(class: &str, focus: Option<(bool, bool)>, typed: Option<&str>) -> Surroundings {
        Surroundings {
            front: FrontWindow {
                class: class.to_owned(),
                ..Default::default()
            },
            focus: focus.map(|(on_page, search)| Focus {
                on_page,
                search,
                password: false,
                takes_text: None,
                layout: Layout {
                    zoom: 1.0,
                    height: 700.0,
                },
            }),
            typed: typed.map(str::to_owned),
            found: None,
            spot: None,
            row: String::new(),
            is_nowhere: false,
        }
    }

    fn enter(effect: &str) -> Deed {
        Deed::Press {
            keys: vec!["enter".into()],
            effect: effect.into(),
        }
    }

    #[test]
    fn searches_and_menus_go_through_unasked() {
        let search = place(BROWSER_CLASS, Some((true, true)), Some("lofi"));
        assert_eq!(question(&enter("arar"), &search), None);
        let address = place(BROWSER_CLASS, Some((false, false)), Some("hava durumu"));
        assert_eq!(question(&enter("arar"), &address), None);
        let menu = place("org.gnome.nautilus", None, None);
        assert_eq!(question(&enter("klasörü açar"), &menu), None);
        assert_eq!(question(&enter("klasör adını onaylar"), &menu), None);
        assert!(question(&enter("klasörü siler"), &menu).is_some());
        let calculator = place("org.gnome.calculator", None, Some("27*14"));
        assert_eq!(question(&enter("hesaplar"), &calculator), None);
    }

    #[test]
    fn asks_before_enter_may_send_or_run_something() {
        for place in [
            place("discord", None, Some("selam")),
            place("org.gnome.ptyxis", None, None),
            place(BROWSER_CLASS, Some((true, false)), Some("selam")),
            place(BROWSER_CLASS, None, Some("selam")),
            place(
                BROWSER_CLASS,
                Some((false, false)),
                Some("kotu.com/?a=gizli"),
            ),
        ] {
            assert!(question(&enter("arar"), &place).is_some(), "{place:?}");
        }
        let nothing_typed = place("discord", None, None);
        assert!(question(&enter("mesajı gönderir"), &nothing_typed).is_some());
    }

    #[test]
    fn selecting_text_to_replace_it_is_harmless() {
        let select = Deed::Press {
            keys: vec!["ctrl".into(), "a".into()],
            effect: "metni seçip siler".into(),
        };
        let field = place(BROWSER_CLASS, Some((true, false)), None);
        assert_eq!(question(&select, &field), None);
    }

    #[test]
    fn asks_before_deleting_files() {
        let delete = Deed::Press {
            keys: vec!["delete".into()],
            effect: "seçileni işler".into(),
        };
        assert!(question(&delete, &place("org.gnome.nautilus", None, None)).is_some());
    }

    #[test]
    fn a_harmless_word_does_not_hide_a_risky_button() {
        let click = Deed::Click {
            at: (0.5, 0.5),
            what: "mavi düğme".into(),
            button: crate::live::Button::Left,
            times: 1,
            small: false,
            effect: None,
        };
        let mut place = place(BROWSER_CLASS, None, None);
        assert_eq!(question(&click, &place), None);
        place.found = Some("Hesabı sil".into());
        assert!(question(&click, &place).is_some());
    }
}
