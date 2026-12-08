use crate::compile_db;
use crate::config::{Manifest, find_project_root};
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn execute(key: &str, value: &str) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let mut manifest = Manifest::load(&root)?;

    manifest.set_key(key, value)?;
    manifest.save(&root)?;
    compile_db::sync(&root, &manifest, None)?;

    ui::success(&format!(
        "Updated {} = {}",
        key.cyan().bold(),
        value.yellow()
    ));
    Ok(())
}
