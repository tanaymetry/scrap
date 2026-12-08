mod cli;
mod commands;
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

    match cli.command {
        Commands::New { name } => commands::new::execute(&name),
        Commands::Add {
            libraries,
            git,
            tag,
            include,
            refresh,
        } => commands::add::execute(
            &libraries,
            git.as_deref(),
            tag.as_deref(),
            include.as_deref(),
            refresh,
        ),
        Commands::Remove { libraries } => commands::remove::execute(&libraries),
        Commands::Build => commands::build::execute(),
        Commands::Run => commands::run::execute(),
        Commands::Set { key, value } => commands::set::execute(&key, &value),
        Commands::Get { key } => commands::get::execute(&key),
        Commands::Status => commands::status::execute(),
        Commands::Clean => commands::clean::execute(),
    }
}
