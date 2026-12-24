mod aim;
mod browser;
mod command;
mod control;
mod daemon;
mod live;
mod model;
mod paths;
mod senses;
mod settings;
mod shell;
mod system;
mod voice;

use clap::{Parser, Subcommand};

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
    /// Relay between the browser and the assistant; started by the browser
    BrowserHost,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Standard output belongs to the browser in host mode, so logs go to stderr.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    match Cli::parse().action {
        Action::Run => daemon::run().await,
        Action::Ask { words } => {
            println!("{}", control::ask(&words.join(" ")).await?);
            Ok(())
        }
        Action::BrowserHost => browser::host::run().await,
    }
}
