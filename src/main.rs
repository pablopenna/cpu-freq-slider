use clap::Parser;
use cli::Cli;

use crate::app::App;
use crate::domain::core_frequency_manager;

mod action;
mod app;
mod cli;
mod components;
mod config;
mod domain;
mod errors;
mod logging;
mod tui;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    crate::errors::init()?;
    crate::logging::init()?;

    let args = Cli::parse();
    core_frequency_manager::init(args.dry_run)?;
    let mut app = App::new(args.tick_rate, args.frame_rate)?;
    app.run().await?;
    Ok(())
}
