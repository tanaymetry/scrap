use std::path::PathBuf;
use thiserror::Error;

/// Domain-specific errors for Scrap with clear, actionable messages.
#[derive(Debug, Error)]
pub enum ScrapError {
    #[error("invalid project name '{name}': {reason}")]
    InvalidProjectName { name: String, reason: String },

    #[error("destination '{path}' already exists and is not empty")]
    DirectoryAlreadyExists { path: PathBuf },

    #[error("could not find 'scrap.toml' in current directory or any parent directory")]
    ManifestNotFound,

    #[error("unknown configuration key '{key}'")]
    UnknownConfigKey { key: String },

    #[error("invalid value '{value}' for '{key}': {reason}")]
    InvalidConfigValue {
        key: String,
        value: String,
        reason: String,
    },

    #[error("no suitable C++ compiler found (requested: '{requested}'). Install g++ or clang++, or set 'compiler' to a valid path")]
    CompilerNotFound { requested: String },

    #[error("no C++ source files found in '{dir}'")]
    NoSourceFiles { dir: PathBuf },

    #[error("compilation failed (exit code {code})")]
    BuildFailed { code: i32 },

    #[error("library '{name}' was not found in the junkyard index (use `scrap add {name} --git <url>` for custom repos)")]
    UnknownDependency { name: String },

    #[error("dependency '{name}' is not in scrap.toml")]
    DependencyNotFound { name: String },

    #[error("git command failed: {message}")]
    GitFailed { message: String },

    #[error("local dependency path '{path}' does not exist or is not a directory")]
    LocalDependencyNotFound { path: PathBuf },

    #[error("no built binary found at '{path}'\n  Run `scrap build` to compile the project, or `scrap build run` to build and execute in one command.")]
    NoBuiltBinary { path: PathBuf },

    #[error("execution failed (exit code {code})")]
    RunFailed { code: i32 },
}
