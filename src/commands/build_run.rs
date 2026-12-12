use crate::commands::build;
use crate::config::find_project_root;
use anyhow::{Context, Result};

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir()
        .context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;

    // Build (respecting cache) and immediately execute the resulting binary.
    // `--yes` skips the "nothing changed" confirmation prompt.
    let exe = build::build_project(&root, false, true)?;

    let status = std::process::Command::new(&exe)
        .current_dir(&root)
        .status()
        .with_context(|| format!("failed to run '{}'", exe.display()))?;

    if !status.success() {
        anyhow::bail!("execution failed (exit code {})", status.code().unwrap_or(1));
    }

    Ok(())
}
