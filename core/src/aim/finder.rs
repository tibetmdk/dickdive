//! Asks whoever draws a place on the screen what is there.

use std::time::Duration;

use anyhow::{Context, Result};
use tokio::time::{sleep, timeout};

use super::a11y::Node;
use super::apps::Apps;
use super::choose::{choose, choose_slider, is_called, is_unmistakable, pins_down, spot_on};
use super::likeness::{ALIKE, likeness};
use super::rows::{at_place, in_right_row};
use crate::browser::{BrowserLink, Rect, Target, Track};
use crate::shell::{BROWSER_CLASS, Hand, Window, to_page, to_screen};

type Spot = (f64, f64);

/// Whoever takes longer is acted on without their opinion.
const ANSWERS: Duration = Duration::from_millis(400);
/// A slider that was clicked shows its new value after this long.
const SLIDES: Duration = Duration::from_millis(120);
/// Until a page that was scrolled can be seen in the pictures.
const SCROLLS: Duration = Duration::from_millis(150);
const CLOSE_ENOUGH: f64 = 0.015;

#[derive(Clone)]
pub struct Finder {
    hand: Hand,
    browser: BrowserLink,
    apps: Apps,
}

/// Where a click belongs.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub spot: Spot,
    /// What it is really called.
    pub name: Option<String>,
    /// Applications press their buttons themselves.
    pub node: Option<Node>,
    /// Whether it is there to choose one of several from.
    pub list: bool,
}

impl Found {
    /// The place as it was guessed.
    pub fn guess(spot: Spot) -> Self {
        Self {
            spot,
            name: None,
            node: None,
            list: false,
        }
    }

    /// Whether it goes by the name that the model has for it.
    pub fn is_called(&self, what: &str) -> bool {
        let name = self.name.as_deref().unwrap_or_default();
        likeness(what, name) >= ALIKE
    }

    pub fn is_guess(&self) -> bool {
        self.name.is_none() && self.node.is_none()
    }
}

pub struct Slider {
    pub target: Target,
    /// Only applications move their sliders themselves.
    node: Option<Node>,
}

impl Finder {
    pub fn new(hand: Hand, browser: BrowserLink) -> Self {
        Self {
            hand,
            browser,
            apps: Apps::default(),
        }
    }

    /// Returns nothing when nobody knows what is there. `about` is all that is said
    /// about the click.
    pub async fn find(&self, at: Spot, what: &str, about: &str, small: bool) -> Option<Found> {
        let (targets, nodes): (Vec<_>, Vec<_>) = self.around(at, what).await.into_iter().unzip();
        let chosen = choose(&targets, at, what).filter(|it| !small || pins_down(it, what));
        let names: Vec<&str> = targets.iter().map(|it| it.name.as_str()).collect();
        tracing::debug!(
            what,
            chosen = chosen.map(|it| &it.name),
            ?names,
            "around the place"
        );
        let target = in_right_row(&targets, chosen?, about);
        let node = nodes[index_of(&targets, target)].clone();
        if let Some(node) = &node
            && !(is_called(target, what)
                && is_unmistakable(&targets, target, at)
                && self.apps.can_press(node).await)
        {
            tracing::debug!("the application cannot press it, or it could be another one");
            return None;
        }
        Some(Found {
            // Applications do not know their places well enough to go by them.
            spot: if node.is_some() {
                at
            } else {
                spot_on(target, at)
            },
            name: Some(target.name.clone()).filter(|name| !name.is_empty()),
            node,
            list: target.list,
        })
    }

    /// Finds something by its name that is on the page around a place, but not in
    /// view. The page is scrolled to it.
    pub async fn bring(&self, at: Spot, what: &str) -> Option<Found> {
        let asked = async {
            let window = self.hand.look_at(at).await.ok()?.window?;
            if window.opaque || window.class != BROWSER_CLASS {
                return None;
            }
            let brought = self.browser.bring(what).await.ok()?;
            if brought.scrolled {
                let is_seen = brought.area.is_some();
                tracing::info!(what, is_seen, "scrolled the page to it");
            }
            let area = to_screen(brought.layout, window.area, brought.area?);
            sleep(SCROLLS).await;
            Some(Found {
                spot: (area.x + area.width / 2.0, area.y + area.height / 2.0),
                name: Some(what.to_owned()),
                node: None,
                list: brought.list,
            })
        };
        let brought = timeout(ANSWERS, asked).await;
        if brought.is_err() {
            tracing::info!(what, "looked for further down, without an answer in time");
        }
        brought.ok().flatten()
    }

    /// The same button in another row, when a place is in the wrong one.
    pub async fn right_row(&self, at: Spot, about: &str) -> Option<Spot> {
        let (targets, _): (Vec<_>, Vec<_>) = self.around(at, "").await.into_iter().unzip();
        let there = at_place(&targets, at)?;
        let right = in_right_row(&targets, there, about);
        (right != there).then(|| spot_on(right, at))
    }

    pub async fn find_slider(&self, at: Spot, what: &str) -> Result<Slider> {
        let (targets, nodes): (Vec<_>, Vec<_>) = self.around(at, "").await.into_iter().unzip();
        let target = choose_slider(&targets, at, what)
            .context("burada yerini bildiren bir çubuk yok, click ya da drag ile dene")?;
        Ok(Slider {
            target: target.clone(),
            node: nodes[index_of(&targets, target)].clone(),
        })
    }

    /// The real edges of what is meant in an area, when it goes by that name.
    /// Applications do not know their places well enough to be asked.
    pub async fn area_of(&self, area: Rect, what: &str) -> Option<Rect> {
        let middle = (area.x + area.width / 2.0, area.y + area.height / 2.0);
        let around = self.around(middle, what).await.into_iter();
        let targets: Vec<Target> = around
            .filter_map(|(target, node)| node.is_none().then_some(target))
            .collect();
        let target = choose(&targets, middle, what)?;
        is_called(target, what).then_some(target.area)
    }

    pub async fn press(&self, node: &Node) -> Result<()> {
        self.apps.press(node).await
    }

    /// Moves a slider with the real mouse where possible. Returns where it is then.
    pub async fn slide(&self, slider: &Slider, fraction: f64) -> Result<f64> {
        if let Some(node) = &slider.node {
            return self.apps.slide(node, fraction).await;
        }
        let mut aim = fraction;
        self.hand.click(on_track(&slider.target, aim), 1, 1).await?;
        let mut reached = self.value_of(slider).await;
        if let Some(value) = reached.filter(|value| (value - fraction).abs() > CLOSE_ENOUGH) {
            // The ends are not always where they seem to be.
            aim = (aim + fraction - value).clamp(0.0, 1.0);
            self.hand.click(on_track(&slider.target, aim), 1, 1).await?;
            reached = self.value_of(slider).await;
        }
        reached.context("çubuğun yeni değeri okunamadı, görüntüye bak")
    }

    async fn value_of(&self, slider: &Slider) -> Option<f64> {
        sleep(SLIDES).await;
        let Rect {
            x,
            y,
            width,
            height,
        } = slider.target.area;
        let middle = (x + width / 2.0, y + height / 2.0);
        let around = self.around(middle, "").await;
        let targets: Vec<Target> = around.into_iter().map(|(target, _)| target).collect();
        let same = choose_slider(&targets, middle, &slider.target.name)?;
        same.track.map(|track| track.value)
    }

    async fn around(&self, at: Spot, what: &str) -> Vec<(Target, Option<Node>)> {
        match timeout(ANSWERS, self.ask(at, what)).await {
            Ok(Ok(around)) => around,
            Ok(Err(error)) => {
                tracing::debug!("nobody knows this place: {error:#}");
                Vec::new()
            }
            Err(_) => {
                tracing::debug!("nobody told about this place in time");
                Vec::new()
            }
        }
    }

    async fn ask(&self, at: Spot, what: &str) -> Result<Vec<(Target, Option<Node>)>> {
        let view = self.hand.look_at(at).await?;
        if let Some(targets) = view.targets {
            return Ok(targets.into_iter().map(|it| (it, None)).collect());
        }
        let window = view.window.context("orada bir pencere yok")?;
        tracing::debug!(?window, "whose place it is");
        if window.opaque {
            return Ok(Vec::new());
        }
        if window.class == BROWSER_CLASS {
            let targets = self.ask_page(&window, at, what).await?;
            return Ok(targets.into_iter().map(|it| (it, None)).collect());
        }
        let targets = self.apps.around(&window, at).await?;
        Ok(targets
            .into_iter()
            .map(|(target, node)| (target, Some(node)))
            .collect())
    }

    async fn ask_page(&self, window: &Window, at: Spot, what: &str) -> Result<Vec<Target>> {
        let layout = self.browser.focus().await?.layout;
        let place = to_page(layout, window.area, at).context("orası sayfada değil")?;
        let around = self.browser.around(place, what).await?;
        let on_screen = |target: Target| Target {
            area: to_screen(around.layout, window.area, target.area),
            row: target.row,
            track: target.track.map(|track| Track {
                inset: track.inset * around.layout.zoom,
                ..track
            }),
            ..target
        };
        Ok(around.targets.into_iter().map(on_screen).collect())
    }
}

fn index_of(targets: &[Target], target: &Target) -> usize {
    targets.iter().position(|it| it == target).unwrap_or(0)
}

/// The place on a slider for a value. Upright ones are full at the top.
fn on_track(target: &Target, fraction: f64) -> Spot {
    let Rect {
        x,
        y,
        width,
        height,
    } = target.area;
    let inset = target.track.map_or(0.0, |track| track.inset);
    let along = |length: f64, fraction: f64| {
        let place = inset + fraction * (length - 2.0 * inset);
        // The very edge already belongs to the neighbour.
        place.clamp(1.0, (length - 1.0).max(1.0))
    };
    match height > width {
        true => (x + width / 2.0, y + along(height, 1.0 - fraction)),
        false => (x + along(width, fraction), y + height / 2.0),
    }
}
