use crate::compile_db;
use crate::config::{Manifest, find_project_root};
use crate::deps;
use crate::error::ScrapError;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn execute(libraries: &[String]) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let mut manifest = Manifest::load(&root)?;

    for library in libraries {
        if manifest.dependencies.remove(library).is_none() {
            return Err(ScrapError::DependencyNotFound {
                name: library.clone(),
            }
            .into());
        }

        deps::remove_cloned(&root, library)?;
        ui::success(&format!("Removed {}", library.cyan().bold()));
    }

    manifest.save(&root)?;
    compile_db::sync(&root, &manifest, None)?;
    Ok(())
}
