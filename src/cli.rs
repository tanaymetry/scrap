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
    disable_version_flag = true,
    about = "A simple, fast, and scrappy C++ package manager",
    long_about = None,
    styles = cli_styles(),
    arg_required_else_help = true
)]
pub struct Cli {
    /// Print version information
    #[arg(short = 'v', long = "version")]
    pub version: bool,

    /// Update scrap to the latest version from Git
    #[arg(short = 'U', long = "update")]
    pub update: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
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
        /// Library name(s) (e.g. fmt nlohmann_json spdlog).
        /// With --local, this is the path(s) to local library directory(ies).
        libraries: Vec<String>,

        /// Custom Git repository URL (single library only)
        #[arg(long)]
        git: Option<String>,

        /// Add a library from a local path on the system (single library only)
        #[arg(short = 'l', long = "local")]
        local: Option<String>,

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

    /// Initialize Scrap in the current directory (no new folder created)
    Init {
        /// Project name (defaults to current directory name)
        name: Option<String>,
    },

    /// Remove one or more dependencies from scrap.toml
    Remove {
        /// Library name(s) to remove
        #[arg(required = true)]
        libraries: Vec<String>,
    },

    /// Compile the current project
    Build {
        /// Force a rebuild, ignoring the build cache
        #[arg(long)]
        no_cache: bool,

        /// Skip the "nothing changed" prompt and proceed with the build
        #[arg(short = 'y', long = "yes")]
        yes: bool,

        /// Build and immediately execute the resulting binary
        #[command(subcommand)]
        action: Option<BuildAction>,
    },

    /// Execute the previously built binary without rebuilding
    Run,

    /// List available packages from the junkyard index
    List {
        /// Search/filter packages by name (substring match, case-insensitive)
        query: Option<String>,
    },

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

/// Subcommand for `scrap build <action>`
#[derive(Debug, Subcommand)]
pub enum BuildAction {
    /// Build and immediately execute the resulting binary
    Run,
}
