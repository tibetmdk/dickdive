//! Works the real mouse and keyboard of the desktop.

use anyhow::{Result, anyhow};
use serde::Deserialize;

use super::proxy::OverlayProxy;
use crate::browser::{Rect, Target};

#[derive(Clone)]
pub struct Hand(pub(super) OverlayProxy<'static>);

/// What the keyboard is talking to.
#[derive(Debug, Clone, Default)]
pub struct FrontWindow {
    pub class: String,
    pub wants_password: bool,
}

/// One of the screens on the desk.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkScreen {
    /// What the system calls it, such as "DP-1".
    pub name: String,
    /// What is written on it, such as "MSI G27C4X".
    pub title: String,
    pub area: Rect,
    /// Where the orb moves all the time, maybe on another screen.
    pub orb: Rect,
}

/// What is at a place on the screen: a window, or the desktop's own menus and
/// panels with everything that can be operated there.
#[derive(Debug, Default, Deserialize)]
pub struct View {
    pub window: Option<Window>,
    pub targets: Option<Vec<Target>>,
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Window {
    pub class: String,
    pub pid: u32,
    pub area: Rect,
    /// Closed on its own, without the application.
    pub dialog: bool,
    /// Menus of applications do not tell what is in them.
    pub opaque: bool,
}

impl Hand {
    pub(super) fn new(proxy: OverlayProxy<'static>) -> Self {
        Self(proxy)
    }

    /// Buttons are numbered as usual: 1 left, 2 middle, 3 right.
    pub async fn click(&self, (x, y): (f64, f64), button: u32, times: u32) -> Result<()> {
        self.0.click(x, y, button, times).await.map_err(plain)
    }

    /// Lets go of the mouse, whatever it is doing.
    pub async fn rest(&self) {
        if let Err(error) = self.0.rest().await {
            tracing::warn!("the mouse was not let go of: {error}");
        }
    }

    /// Shows a click without pressing anything.
    pub async fn point(&self, (x, y): (f64, f64)) -> Result<()> {
        self.0.point(x, y).await.map_err(plain)
    }

    pub async fn drag(&self, from: (f64, f64), to: (f64, f64)) -> Result<()> {
        self.0.drag(from.0, from.1, to.0, to.1).await.map_err(plain)
    }

    /// Draws each stroke without lifting the pointer in between.
    pub async fn trace(&self, strokes: &[Vec<(f64, f64)>]) -> Result<()> {
        self.0.trace(strokes).await.map_err(plain)
    }

    pub async fn scroll(&self, (x, y): (f64, f64), down: bool, steps: u32) -> Result<()> {
        self.0.scroll(x, y, down, steps).await.map_err(plain)
    }

    pub async fn press(&self, keys: &[String]) -> Result<()> {
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        self.0.press_keys(&keys).await.map_err(plain)
    }

    pub async fn write(&self, text: &str) -> Result<()> {
        self.0.insert_text(text).await.map_err(plain)
    }

    pub async fn open_app(&self, name: &str) -> Result<String> {
        self.0.open_app(name).await.map_err(plain)
    }

    /// Takes an open application to the screen of that name.
    pub async fn move_app(&self, name: &str, screen: &str) -> Result<String> {
        self.0.move_app(name, screen).await.map_err(plain)
    }

    pub async fn look_at(&self, (x, y): (f64, f64)) -> Result<View> {
        let view = self.0.look_at(x, y).await.map_err(plain)?;
        Ok(serde_json::from_str(&view)?)
    }

    pub async fn closeup(&self, area: Rect) -> Result<Vec<u8>> {
        let Rect {
            x,
            y,
            width,
            height,
        } = area;
        self.0.closeup(x, y, width, height).await.map_err(plain)
    }

    pub async fn running_apps(&self) -> Result<Vec<String>> {
        self.0.running_apps().await.map_err(plain)
    }

    /// The parts of our own bubble with something to read in them.
    pub async fn bubble_areas(&self) -> Result<Vec<Rect>> {
        let areas = self.0.bubble_areas().await.map_err(plain)?;
        let rect = |(x, y, width, height)| Rect {
            x,
            y,
            width,
            height,
        };
        Ok(areas.into_iter().map(rect).collect())
    }

    pub async fn front_window(&self) -> Result<FrontWindow> {
        let (class, wants_password) = self.0.front_window().await.map_err(plain)?;
        Ok(FrontWindow {
            class: class.to_lowercase(),
            wants_password,
        })
    }

    pub async fn work_screen(&self) -> Result<WorkScreen> {
        let screen = self.0.work_screen().await.map_err(plain)?;
        Ok(described(screen, self.orb().await?))
    }

    /// Has the keyboard talk to a window on that screen. Says whether one is there.
    pub async fn focus_screen(&self, name: &str) -> Result<bool> {
        self.0.focus_screen(name).await.map_err(plain)
    }

    /// Where the window of an application is that was used last.
    pub async fn window_area(&self, class: &str) -> Result<Rect> {
        let (x, y, width, height) = self.0.find_window(class).await.map_err(plain)?;
        Ok(Rect {
            x,
            y,
            width,
            height,
        })
    }

    /// Every screen on the desk, the main one first.
    pub async fn screens(&self) -> Result<Vec<WorkScreen>> {
        let screens = self.0.screens().await.map_err(plain)?;
        let orb = self.orb().await?;
        Ok(screens.into_iter().map(|it| described(it, orb)).collect())
    }

    async fn orb(&self) -> Result<Rect> {
        let (x, y, width, height) = self.0.orb_area().await.map_err(plain)?;
        Ok(Rect {
            x,
            y,
            width,
            height,
        })
    }
}

type Described = (String, String, f64, f64, f64, f64);

fn described((name, title, x, y, width, height): Described, orb: Rect) -> WorkScreen {
    let area = Rect {
        x,
        y,
        width,
        height,
    };
    WorkScreen {
        name,
        title,
        area,
        orb,
    }
}

/// Leaves only what the shell said, without the D-Bus wording around it.
pub(super) fn plain(error: zbus::Error) -> anyhow::Error {
    match error {
        zbus::Error::MethodError(_, Some(reason), _) => anyhow!(reason),
        error => anyhow!("GNOME eklentisi cevap vermedi, oturumu kapatıp aç: {error}"),
    }
}
