mod cli;
mod commands;
mod build_cache;
mod compile_db;
mod compiler;
mod config;
mod deps;
mod error;
mod ui;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            ui::error(&format!("{err:#}"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    if cli.version {
        let version = env!("CARGO_PKG_VERSION");
        ui::success(&format!("scrap v{}", version));
        return Ok(());
    }

    match cli.command {
        Some(Commands::New { name }) => commands::new::execute(&name),
        Some(Commands::Add {
            libraries,
            git,
            tag,
            include,
            refresh,
        }) => commands::add::execute(
            &libraries,
            git.as_deref(),
            tag.as_deref(),
            include.as_deref(),
            refresh,
        ),
        Some(Commands::Remove { libraries }) => commands::remove::execute(&libraries),
        Some(Commands::Build { no_cache, yes, action }) => match action {
            Some(cli::BuildAction::Run) => commands::build_run::execute(),
            None => commands::build::execute(no_cache, yes),
        },
        Some(Commands::Run) => commands::run::execute(),
        Some(Commands::List { query }) => commands::list::execute(query.as_deref()),
        Some(Commands::Set { key, value }) => commands::set::execute(&key, &value),
        Some(Commands::Get { key }) => commands::get::execute(&key),
        Some(Commands::Status) => commands::status::execute(),
        Some(Commands::Clean) => commands::clean::execute(),
        None => Ok(()),
    }
}
