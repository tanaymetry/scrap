use crate::deps::{junkyard_base_url, junkyard_cache_dir};
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;

/// Top-level structure of the aggregate junkyard catalogue.
#[derive(Debug, Deserialize, Default)]
struct Catalogue {
    #[serde(default, rename = "library")]
    pub library: Vec<CatalogueEntry>,
}

/// One library entry from the aggregate catalogue.
#[derive(Debug, Clone, Deserialize)]
pub struct CatalogueEntry {
    pub name: String,
    pub git: String,
    #[serde(rename = "default-tag")]
    pub default_tag: String,
}

pub fn execute(query: Option<&str>) -> Result<()> {
    let cache_root = junkyard_cache_dir().context("could not locate junkyard cache directory")?;
    fs::create_dir_all(&cache_root)
        .with_context(|| format!("failed to create cache dir '{}'", cache_root.display()))?;

    let base_url = junkyard_base_url();
    // catalogue.toml lives at the repo root, one level above the sharded index/
    let origin = base_url.trim_end_matches("/index");
    let catalogue_url = format!("{origin}/catalogue.toml");
    let cat_file = cache_root.join("catalogue.toml");

    // Always refresh the catalogue so `scrap list` reflects the current repo.
    match fetch_catalogue(&catalogue_url, &cat_file) {
        Ok(()) => {}
        Err(err) if cat_file.is_file() => {
            ui::hint(&format!("could not refresh catalogue ({err}), using cached copy"));
        }
        Err(err) => return Err(err),
    }

    let content = fs::read_to_string(&cat_file)
        .with_context(|| format!("failed to read '{}'", cat_file.display()))?;
    let catalogue: Catalogue = toml::from_str(&content)
        .with_context(|| format!("invalid junkyard catalogue at '{}'", cat_file.display()))?;

    let mut entries: Vec<CatalogueEntry> = catalogue.library;
    entries.sort_by(|a, b| a.name.cmp(&b.name));

    if let Some(q) = query {
        let q = q.to_ascii_lowercase();
        entries.retain(|e| e.name.to_ascii_lowercase().contains(&q));
        if entries.is_empty() {
            ui::hint(&format!("No packages matching '{q}' in the junkyard index."));
            return Ok(());
        }
    }

    println!("{}", "Available packages in the junkyard index:".bold());
    for entry in entries {
        let tag = entry.default_tag.dimmed();
        println!(
            "  {} {} (git: {})",
            entry.name.cyan().bold(),
            format!("v{}", tag),
            entry.git.dimmed()
        );
    }

    Ok(())
}

/// Fetch the aggregate catalogue from `url` into `dest`.
fn fetch_catalogue(url: &str, dest: &PathBuf) -> Result<()> {
    let output = std::process::Command::new("curl")
        .args(["-fsSL", url, "-o"])
        .arg(dest)
        .output()
        .context("failed to execute 'curl' to fetch junkyard catalogue")?;

    if !output.status.success() {
        let _ = fs::remove_file(dest);
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(anyhow::anyhow!(
            "catalogue fetch failed ({}): {}",
            output.status,
            stderr
        ));
    }

    Ok(())
}
