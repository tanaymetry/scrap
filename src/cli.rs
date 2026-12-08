use clap::{Parser, Subcommand, builder::styling};

/// Color styling for clap help output.
fn cli_styles() -> styling::Styles {
    styling::Styles::styled()
        .header(styling::AnsiColor::Green.on_default() | styling::Effects::BOLD)
        .usage(styling::AnsiColor::Green.on_default() | styling::Effects::BOLD)
        .literal(styling::AnsiColor::Cyan.on_default() | styling::Effects::BOLD)
        .placeholder(styling::AnsiColor::Yellow.on_default())
}

#[derive(Debug, Parser)]
#[command(
    name = "scrap",
    version,
    about = "A simple, fast, and scrappy C++ package manager",
    long_about = None,
    styles = cli_styles(),
    arg_required_else_help = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Create a new C++ project
    New {
        /// Name of the project to create
        name: String,
    },

    /// Add one or more dependencies to scrap.toml
    Add {
        /// Library name(s) (e.g. fmt nlohmann_json spdlog, or a custom name with --git)
        #[arg(required = true)]
        libraries: Vec<String>,

        /// Custom Git repository URL (single library only)
        #[arg(long)]
        git: Option<String>,

        /// Git tag or branch to check out
        #[arg(long)]
        tag: Option<String>,

        /// Relative include directory inside the repository (defaults to 'include' or root)
        #[arg(long)]
        include: Option<String>,

        /// Re-fetch library metadata from the junkyard branch instead of using local cache
        #[arg(long)]
        refresh: bool,
    },

    /// Remove one or more dependencies from scrap.toml
    Remove {
        /// Library name(s) to remove
        #[arg(required = true)]
        libraries: Vec<String>,
    },

    /// Compile the current project
    Build,

    /// Build and run the current project
    Run,

    /// Set a configuration value in scrap.toml
    Set {
        /// Configuration key (e.g. cxx-standard, compiler, opt-level)
        key: String,
        /// Configuration value
        value: String,
    },

    /// Get a configuration value from scrap.toml
    Get {
        /// Configuration key to read
        key: String,
    },

    /// Show project status and configuration summary
    Status,

    /// Remove build artifacts and temporary files
    Clean,
}
