//! The windows on the desk, by the names people know them by.

use anyhow::Result;

use super::hand::{Hand, plain};

/// Where a window is among the others on its screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Standing {
    Front,
    Behind,
    Minimized,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenWindow {
    /// The name of its application.
    pub app: String,
    /// What the application says it is for. May be empty.
    pub about: String,
    /// What the system calls its screen.
    pub screen: String,
    pub standing: Standing,
}

impl Hand {
    /// The one used last comes first.
    pub async fn windows(&self) -> Result<Vec<OpenWindow>> {
        let windows = self.0.windows().await.map_err(plain)?;
        let described = |(app, about, screen, standing): (_, _, _, String)| OpenWindow {
            app,
            about,
            screen,
            standing: match standing.as_str() {
                "front" => Standing::Front,
                "minimized" => Standing::Minimized,
                _ => Standing::Behind,
            },
        };
        Ok(windows.into_iter().map(described).collect())
    }

    /// Closes all windows of an application or only the one used last. With the
    /// name of a screen, only those there count.
    pub async fn close_app(&self, name: &str, screen: &str, all: bool) -> Result<String> {
        self.0.close_app(name, screen, all).await.map_err(plain)
    }
}
