use crate::config::{Manifest, find_project_root};
use crate::deps;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn execute(library: &str) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let mut manifest = Manifest::load(&root)?;

    let spec = deps::lookup_library(library)?;
    let tag = manifest
        .dependencies
        .get(spec.name)
        .cloned()
        .unwrap_or_else(|| spec.default_tag.to_string());

    let pb = ui::spinner(&format!("Fetching {} ({})...", spec.name, tag));
    deps::ensure_cloned(&root, spec, &tag)?;
    pb.finish_and_clear();

    manifest
        .dependencies
        .insert(spec.name.to_string(), tag.clone());
    manifest.save(&root)?;

    ui::success(&format!(
        "Added {} {}",
        spec.name.cyan().bold(),
        tag.dimmed()
    ));
    Ok(())
}
