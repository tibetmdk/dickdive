//! Wires the parts together.

use std::time::Duration;

use anyhow::Result;
use tokio::sync::mpsc;

use crate::browser::BrowserLink;
use crate::command::Commander;
use crate::shell::Overlay;
use crate::{control, paths};

/// Time for the last answer to reach the person before the process ends.
const FAREWELL: Duration = Duration::from_millis(100);

pub async fn run() -> Result<()> {
    // Opened a second time: let the running assistant show itself instead.
    if let Ok(greeting) = control::ask("").await {
        println!("{greeting}");
        return Ok(());
    }

    let control_listener = paths::bind(paths::control_socket()?)?;
    let browser_listener = paths::bind(paths::browser_socket()?)?;

    let browser = BrowserLink::default();
    let overlay = Overlay::connect().await?;
    let commander = Commander::new(browser.clone(), overlay.clone());
    let (sender, submissions) = mpsc::channel(8);

    let quitting = commander.clone();
    let work = async {
        tokio::try_join!(
            browser.serve(browser_listener),
            control::serve(control_listener, commander.clone()),
            overlay.forward_submissions(sender),
            run_submissions(submissions, commander),
        )
    };

    overlay.show_bubble("Hazırım. Ctrl+Alt+Boşluk ile yazabilirsin.");
    tokio::select! {
        result = work => { result?; }
        () = quitting.quit_requested() => tokio::time::sleep(FAREWELL).await,
    }
    Ok(())
}

async fn run_submissions(mut texts: mpsc::Receiver<String>, commander: Commander) -> Result<()> {
    while let Some(text) = texts.recv().await {
        commander.execute(&text).await;
    }
    Ok(())
}
