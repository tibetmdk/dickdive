//! Asks applications for their buttons, over the accessibility bus that screen
//! readers use. The places they report are off by up to two dozen pixels, so
//! they only tell what is meant. The application then presses it itself.

use std::sync::Arc;

use anyhow::{Context, Result, ensure};
use futures_util::future::join_all;
use tokio::sync::OnceCell;

use super::a11y::{Bus, Node, SLIDER, is_operable};
use super::choose::distance;
use crate::browser::{Rect, Target, Track};
use crate::shell::Window;

type Spot = (f64, f64);

/// What is further away than this is not looked into.
const REACH: f64 = 200.0;
const MOST_NODES: usize = 800;

#[derive(Clone, Default)]
pub struct Apps {
    bus: Arc<OnceCell<Bus>>,
}

struct Item {
    node: Node,
    parent: Option<usize>,
    role: u32,
    name: String,
    area: Rect,
}

impl Apps {
    /// What can be operated around a place, and which node each of it is.
    pub async fn around(&self, window: &Window, at: Spot) -> Result<Vec<(Target, Node)>> {
        let bus = self.bus.get_or_try_init(Bus::connect).await?;
        let mut items = read(bus, window, at).await?;
        name_after_their_texts(&mut items);
        let operable = items.into_iter().filter(|item| is_operable(item.role));
        let found = join_all(operable.map(async |item| {
            let track = match item.role {
                SLIDER => track(bus.value(&item.node).await.ok()?),
                _ => None,
            };
            let target = Target {
                name: item.name,
                area: item.area,
                track: track.map(|value| Track { value, inset: 0.0 }),
                row: String::new(),
                list: false,
            };
            Some((target, item.node))
        }));
        Ok(found.await.into_iter().flatten().collect())
    }

    /// Whether the application can press it itself.
    pub async fn can_press(&self, node: &Node) -> bool {
        match self.bus.get() {
            Some(bus) => bus.has_action(node).await,
            None => false,
        }
    }

    pub async fn press(&self, node: &Node) -> Result<()> {
        let pressed = self.bus()?.press(node).await?;
        ensure!(pressed, "uygulama düğmeye basamadı");
        Ok(())
    }

    /// Moves a slider and returns where it is then.
    pub async fn slide(&self, node: &Node, fraction: f64) -> Result<f64> {
        let bus = self.bus()?;
        let (_, lowest, highest) = bus.value(node).await?;
        let wanted = lowest + fraction * (highest - lowest);
        bus.set_value(node, wanted).await?;
        track(bus.value(node).await?).context("çubuk değerini söylemiyor")
    }

    fn bus(&self) -> Result<&Bus> {
        self.bus.get().context("uygulamaya bağlanılamadı")
    }
}

fn track((value, lowest, highest): (f64, f64, f64)) -> Option<f64> {
    (highest > lowest).then(|| (value - lowest) / (highest - lowest))
}

/// Reads the part of a window around a place, one level after the other.
async fn read(bus: &Bus, window: &Window, at: Spot) -> Result<Vec<Item>> {
    let mut items: Vec<Item> = Vec::new();
    let mut level = vec![(bus.frame(window).await?, None)];
    while !level.is_empty() && items.len() < MOST_NODES {
        let looks = join_all(level.iter().map(|(node, _)| bus.look(node))).await;
        let mut below = Vec::new();
        for ((node, parent), look) in level.into_iter().zip(looks) {
            let Ok(look) = look else { continue };
            let area = Rect {
                x: window.area.x + look.area.x,
                y: window.area.y + look.area.y,
                ..look.area
            };
            let is_far = area.width > 0.0 && distance(area, at) > REACH;
            if !look.is_showing || is_far {
                continue;
            }
            let index = items.len();
            below.extend(look.children.into_iter().map(|child| (child, Some(index))));
            items.push(Item {
                node,
                parent,
                role: look.role,
                name: look.name,
                area,
            });
        }
        level = below;
    }
    Ok(items)
}

/// Rows of a list often have no name themselves, only a text in them.
fn name_after_their_texts(items: &mut [Item]) {
    for index in 0..items.len() {
        let text = items[index].name.clone();
        let mut owner = items[index].parent;
        while let Some(at) = owner.filter(|at| !is_operable(items[*at].role)) {
            owner = items[at].parent;
        }
        if let Some(owner) = owner
            && items[owner].name.is_empty()
        {
            items[owner].name = text;
        }
    }
}
