mod aim;
mod browser;
mod command;
mod control;
mod daemon;
mod journal;
mod judge;
mod live;
mod model;
mod paths;
mod senses;
mod settings;
mod setup;
mod shell;
mod system;
mod voice;

use clap::{Parser, Subcommand};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::prelude::*;

#[derive(Parser)]
#[command(version, about = "Fast desktop assistant for Linux")]
struct Cli {
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Run the assistant in the background
    Run,
    /// Send a request to the running assistant, e.g. `dickdive ask bu sayfa ne hakkında`
    Ask { words: Vec<String> },
    /// Open the window that leads through the setup
    Setup {
        #[command(subcommand)]
        part: Option<setup::Part>,
    },
    /// Relay between the browser and the assistant; started by the browser
    BrowserHost,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let action = Cli::parse().action;
    let journal = match action {
        Action::Run => Some(journal::open(settings::journal_dir()?)),
        _ => None,
    };
    // Standard output belongs to the browser in host mode, so logs go to stderr.
    let console = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_filter(LevelFilter::INFO);
    tracing_subscriber::registry()
        .with(journal)
        .with(console)
        .init();

    match action {
        Action::Run => daemon::run().await,
        Action::Ask { words } => {
            println!("{}", control::ask(&words.join(" ")).await?);
            Ok(())
        }
        Action::Setup { part } => setup::run(part).await,
        Action::BrowserHost => browser::host::run().await,
    }
}
