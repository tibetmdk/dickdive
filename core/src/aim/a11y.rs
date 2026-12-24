//! The accessibility bus itself: single questions about single nodes.

use anyhow::{Context, Result};
use serde::Serialize;
use serde::de::DeserializeOwned;
use zbus::names::OwnedBusName;
use zbus::{Connection, DynamicType, OwnedObjectPath, OwnedVariant, Type, Variant, connection};

use crate::browser::Rect;
use crate::shell::Window;

/// Whose it is, and which one.
pub type Node = (String, OwnedObjectPath);

const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";
const COMPONENT: &str = "org.a11y.atspi.Component";
const ACTION: &str = "org.a11y.atspi.Action";
const VALUE: &str = "org.a11y.atspi.Value";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// Places are counted from the corner of the window.
const IN_WINDOW: u32 = 1;
const SHOWING: u32 = 25;
pub const SLIDER: u32 = 51;

/// Check boxes, combo boxes, list items, menus, tabs, buttons, switches, cells,
/// texts, links, entries and rows of trees.
const OPERABLE: [u32; 21] = [
    7, 8, 11, 26, 32, 33, 35, 37, 40, 43, 44, 45, SLIDER, 52, 56, 61, 62, 79, 88, 91, 130,
];

pub fn is_operable(role: u32) -> bool {
    OPERABLE.contains(&role)
}

/// What a node says about itself.
pub struct Look {
    pub role: u32,
    pub name: String,
    pub is_showing: bool,
    pub area: Rect,
    pub children: Vec<Node>,
}

#[derive(Clone)]
pub struct Bus(Connection);

impl Bus {
    pub async fn connect() -> Result<Self> {
        let session = Connection::session().await?;
        let reply = session
            .call_method(
                Some("org.a11y.Bus"),
                "/org/a11y/bus",
                Some("org.a11y.Bus"),
                "GetAddress",
                &(),
            )
            .await?;
        let address: String = reply.body().deserialize()?;
        let bus = connection::Builder::address(address.as_str());
        Ok(Self(bus.build().await?))
    }

    async fn ask<B, R>(&self, node: &Node, interface: &str, method: &str, body: &B) -> Result<R>
    where
        B: Serialize + DynamicType + Sync,
        R: DeserializeOwned + Type,
    {
        let (name, path) = (node.0.as_str(), &node.1);
        let reply = self
            .0
            .call_method(Some(name), path, Some(interface), method, body)
            .await?;
        Ok(reply.body().deserialize()?)
    }

    async fn property<T>(&self, node: &Node, interface: &str, name: &str) -> Result<T>
    where
        T: TryFrom<OwnedVariant>,
        T::Error: std::error::Error + Send + Sync + 'static,
    {
        let value: OwnedVariant = self
            .ask(node, PROPERTIES, "Get", &(interface, name))
            .await?;
        Ok(T::try_from(value)?)
    }

    async fn children(&self, node: &Node) -> Result<Vec<Node>> {
        self.ask(node, ACCESSIBLE, "GetChildren", &()).await
    }

    async fn area(&self, node: &Node) -> Result<Rect> {
        let ((x, y, width, height),): ((i32, i32, i32, i32),) = self
            .ask(node, COMPONENT, "GetExtents", &(IN_WINDOW,))
            .await?;
        Ok(Rect {
            x: x.into(),
            y: y.into(),
            width: width.into(),
            height: height.into(),
        })
    }

    async fn is_showing(&self, node: &Node) -> Result<bool> {
        let states: Vec<u32> = self.ask(node, ACCESSIBLE, "GetState", &()).await?;
        Ok(states.first().is_some_and(|it| it & (1 << SHOWING) != 0))
    }

    pub async fn look(&self, node: &Node) -> Result<Look> {
        let nowhere = Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        let (role, name, is_showing, area, children) = tokio::join!(
            self.ask(node, ACCESSIBLE, "GetRole", &()),
            self.property(node, ACCESSIBLE, "Name"),
            self.is_showing(node),
            self.area(node),
            self.children(node),
        );
        Ok(Look {
            role: role?,
            name: name.unwrap_or_default(),
            is_showing: is_showing?,
            area: area.unwrap_or(nowhere),
            children: children.unwrap_or_default(),
        })
    }

    pub async fn has_action(&self, node: &Node) -> bool {
        self.property::<i32>(node, ACTION, "NActions")
            .await
            .is_ok_and(|actions| actions > 0)
    }

    /// Does what a click on it would do.
    pub async fn press(&self, node: &Node) -> Result<bool> {
        self.ask(node, ACTION, "DoAction", &(0_i32,)).await
    }

    /// Where a slider is, and its two ends.
    pub async fn value(&self, node: &Node) -> Result<(f64, f64, f64)> {
        let read = |name| self.property::<f64>(node, VALUE, name);
        tokio::try_join!(
            read("CurrentValue"),
            read("MinimumValue"),
            read("MaximumValue")
        )
    }

    pub async fn set_value(&self, node: &Node, value: f64) -> Result<()> {
        let body = (VALUE, "CurrentValue", Variant::from(value));
        self.ask(node, PROPERTIES, "Set", &body).await
    }

    /// The node of a window on the screen.
    pub async fn frame(&self, window: &Window) -> Result<Node> {
        let registry = (
            "org.a11y.atspi.Registry".to_owned(),
            OwnedObjectPath::try_from("/org/a11y/atspi/accessible/root")?,
        );
        for application in self.children(&registry).await? {
            if self.pid(&application.0).await.ok() != Some(window.pid) {
                continue;
            }
            for frame in self.children(&application).await? {
                let area = self.area(&frame).await?;
                if is_same_size(area, window.area) && self.is_showing(&frame).await? {
                    return Ok(frame);
                }
            }
        }
        None.context("uygulama düğmelerinin yerini bildirmiyor")
    }

    async fn pid(&self, name: &str) -> Result<u32> {
        let name = OwnedBusName::try_from(name)?;
        let bus = zbus::fdo::DBusProxy::new(&self.0).await?;
        Ok(bus.get_connection_unix_process_id(name.into()).await?)
    }
}

/// An application may have several windows.
fn is_same_size(area: Rect, window: Rect) -> bool {
    (area.width - window.width).abs() + (area.height - window.height).abs() <= 4.0
}
