//! Carries out commands: finds the element, acts on it and shows it on screen.

use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use tokio::sync::Notify;

use super::matching;
use super::parse::{Command, parse};
use crate::browser::{BrowserLink, Element, Layout};
use crate::shell::Overlay;

const HELP: &str = "Şimdilik şunları anlıyorum: tıkla <ad>, göster <ad>, listele, çık";

#[derive(Clone)]
pub struct Commander {
    browser: BrowserLink,
    overlay: Overlay,
    quit: Arc<Notify>,
}

impl Commander {
    pub fn new(browser: BrowserLink, overlay: Overlay) -> Self {
        Self {
            browser,
            overlay,
            quit: Arc::default(),
        }
    }

    /// Completes when the person asks the assistant to quit.
    pub async fn quit_requested(&self) {
        self.quit.notified().await;
    }

    /// Runs a command and returns the answer, which is also shown in the bubble.
    pub async fn execute(&self, text: &str) -> String {
        let started = Instant::now();
        let answer = match parse(text) {
            Some(command) => self
                .run(command)
                .await
                .unwrap_or_else(|error| format!("Olmadı: {error:#}")),
            None => HELP.to_owned(),
        };
        tracing::info!(command = text, elapsed = ?started.elapsed(), "done");
        self.overlay.show_bubble(&answer);
        answer
    }

    async fn run(&self, command: Command) -> Result<String> {
        match command {
            Command::Click(name) => self.click(&name).await,
            Command::Show(name) => self.show(&name).await,
            Command::List => self.list().await,
            Command::Quit => {
                self.quit.notify_one();
                Ok("Kapandı".to_owned())
            }
        }
    }

    async fn click(&self, name: &str) -> Result<String> {
        let started = Instant::now();
        let (layout, element) = self.find(name).await?;
        let found = started.elapsed();

        // The cursor is only for show, so the click does not wait for it.
        self.overlay.point_at(layout, element.rect);
        self.browser.click(element.reference).await?;

        let total = started.elapsed();
        Ok(format!(
            "“{}” tıklandı ({} ms: bulma {}, tıklama {})",
            element.name,
            total.as_millis(),
            found.as_millis(),
            (total - found).as_millis(),
        ))
    }

    async fn show(&self, name: &str) -> Result<String> {
        let (layout, element) = self.find(name).await?;
        self.overlay.highlight(layout, element.rect, &element.name);
        Ok(format!("“{}” burada", element.name))
    }

    async fn list(&self) -> Result<String> {
        let elements = self.browser.snapshot().await?.elements;
        let lines = elements
            .iter()
            .filter(|element| !element.name.is_empty())
            .map(|element| {
                format!(
                    "{:>4}  {:<10} {}",
                    element.reference, element.role, element.name
                )
            });
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }

    async fn find(&self, name: &str) -> Result<(Layout, Element)> {
        let snapshot = self.browser.snapshot().await?;
        let element = matching::find(&snapshot.elements, name)
            .with_context(|| format!("ekranda “{name}” yok"))?;
        Ok((snapshot.layout, element.clone()))
    }
}
