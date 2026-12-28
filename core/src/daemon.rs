//! Wires the parts together.

use std::time::Duration;

use anyhow::Result;
use tokio::sync::mpsc;

use crate::browser::BrowserLink;
use crate::command::{Commander, Habits, Purpose};
use crate::model::Model;
use crate::shell::{Input, Overlay};
use crate::{control, paths, settings, setup};

/// Time for the last answer to reach the person before the process ends.
const FAREWELL: Duration = Duration::from_millis(100);

pub async fn run() -> Result<()> {
    // Opened a second time: let the running assistant show itself instead.
    if let Ok(greeting) = control::ask("").await {
        println!("{greeting}");
        return Ok(());
    }

    if setup::is_needed().await {
        return setup::open();
    }

    let control_listener = paths::bind(paths::control_socket()?)?;
    let browser_listener = paths::bind(paths::browser_socket()?)?;

    tracing::info!(version = env!("CARGO_PKG_VERSION"), "started");
    let browser = BrowserLink::default();
    let overlay = Overlay::connect().await?;
    let model = Model::new();
    if let Err(error) = &model {
        tracing::warn!("no model: {error:#}");
    }
    let habits = Habits::load(settings::habits_file()?);
    let commander = Commander::new(browser.clone(), overlay.clone(), model, habits);
    let (sender, inputs) = mpsc::channel(8);

    let host = commander.clone();
    let work = async {
        tokio::try_join!(
            browser.serve(browser_listener),
            control::serve(control_listener, commander.clone()),
            overlay.forward_inputs(sender),
            handle_inputs(inputs, commander),
        )
    };

    host.prepare();
    host.execute("").await;
    tokio::select! {
        result = work => { result?; }
        () = host.quit_requested() => tokio::time::sleep(FAREWELL).await,
    }
    Ok(())
}

async fn handle_inputs(mut inputs: mpsc::Receiver<Input>, commander: Commander) -> Result<()> {
    while let Some(input) = inputs.recv().await {
        tracing::debug!(?input, "from the person");
        let commander = commander.clone();
        match input {
            Input::Opened => commander.prepare(),
            Input::Stopped => commander.stop(),
            Input::Speak => {
                tokio::spawn(async move { commander.listen(Purpose::Request).await });
            }
            Input::Dictate => {
                tokio::spawn(async move { commander.listen(Purpose::Dictation).await });
            }
            // Not a new request, but the answer the current one waits for.
            Input::Submitted(answer) if commander.settle_question(&answer) => {}
            Input::Submitted(request) => {
                // A new request replaces the one being worked on.
                commander.stop();
                tokio::spawn(async move { commander.execute(&request).await });
            }
        }
    }
    Ok(())
}
