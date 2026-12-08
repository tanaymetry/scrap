use crate::config::{Manifest, find_project_root};
use anyhow::{Context, Result};

pub fn execute(key: &str) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let manifest = Manifest::load(&root)?;

    let value = manifest.get_key(key)?;
    println!("{value}");
    Ok(())
}
