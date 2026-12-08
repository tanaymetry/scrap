use crate::commands::build;
use crate::config::find_project_root;
use crate::error::ScrapError;
use anyhow::{Context, Result};
use std::process::Command;

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let exe = build::build_project(&root)?;

    let status = Command::new(&exe)
        .current_dir(&root)
        .status()
        .with_context(|| format!("failed to run '{}'", exe.display()))?;

    if !status.success() {
        return Err(ScrapError::BuildFailed {
            code: status.code().unwrap_or(1),
        }
        .into());
    }

    Ok(())
}
