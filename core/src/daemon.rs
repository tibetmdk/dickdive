//! Wires the parts together.

use anyhow::Result;
use tokio::sync::mpsc;

use crate::browser::BrowserLink;
use crate::command::Commander;
use crate::shell::Overlay;
use crate::{control, paths};

pub async fn run() -> Result<()> {
    let control_listener = paths::bind(paths::control_socket()?)?;
    let browser_listener = paths::bind(paths::browser_socket()?)?;

    let browser = BrowserLink::default();
    let overlay = Overlay::connect().await?;
    let commander = Commander::new(browser.clone(), overlay.clone());
    let (sender, submissions) = mpsc::channel(8);

    tracing::info!("ready");
    tokio::try_join!(
        browser.serve(browser_listener),
        control::serve(control_listener, commander.clone()),
        overlay.forward_submissions(sender),
        run_submissions(submissions, commander),
    )?;
    Ok(())
}

async fn run_submissions(mut texts: mpsc::Receiver<String>, commander: Commander) -> Result<()> {
    while let Some(text) = texts.recv().await {
        commander.execute(&text).await;
    }
    Ok(())
}
