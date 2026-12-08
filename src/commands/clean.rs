use crate::config::{Manifest, find_project_root};
use crate::ui;
use anyhow::{Context, Result};
use std::fs;

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let manifest = Manifest::load(&root)?;

    let target_dir = root.join(&manifest.settings.target_dir);
    if target_dir.exists() {
        fs::remove_dir_all(&target_dir)
            .with_context(|| format!("failed to remove '{}'", target_dir.display()))?;
        ui::success(&format!("Cleaned '{}'", manifest.settings.target_dir));
    } else {
        ui::hint("Nothing to clean");
    }

    Ok(())
}
