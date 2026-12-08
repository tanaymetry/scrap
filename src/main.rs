mod cli;
mod commands;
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

    match cli.command {
        Commands::New { name } => commands::new::execute(&name),
        Commands::Add {
            library,
            git,
            tag,
            include,
            refresh,
        } => commands::add::execute(
            &library,
            git.as_deref(),
            tag.as_deref(),
            include.as_deref(),
            refresh,
        ),
        Commands::Remove { library } => commands::remove::execute(&library),
        Commands::Build => commands::build::execute(),
        Commands::Run => commands::run::execute(),
        Commands::Set { key, value } => commands::set::execute(&key, &value),
        Commands::Get { key } => commands::get::execute(&key),
        Commands::Status => commands::status::execute(),
        Commands::Clean => commands::clean::execute(),
    }
}
