use crate::deps::{junkyard_cache_dir, JunkyardEntry};
use crate::error::ScrapError;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::fs;
use std::path::PathBuf;

pub fn execute(query: Option<&str>) -> Result<()> {
    let cache_root = junkyard_cache_dir().context("could not locate junkyard cache directory")?;

    if !cache_root.is_dir() {
        return Err(ScrapError::JunkyardNotFound.into());
    }

    let mut entries: Vec<JunkyardEntry> = Vec::new();
    collect_entries(&cache_root, &mut entries)?;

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

/// Recursively collect every `*.toml` index entry under `dir`.
fn collect_entries(dir: &PathBuf, out: &mut Vec<JunkyardEntry>) -> Result<()> {
    for entry in fs::read_dir(dir)
        .with_context(|| format!("failed to read '{}'", dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_entries(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            let content =
                fs::read_to_string(&path).with_context(|| format!("failed to read '{}'", path.display()))?;
            let entry: JunkyardEntry = toml::from_str(&content)
                .with_context(|| format!("invalid junkyard entry at '{}'", path.display()))?;
            out.push(entry);
        }
    }
    Ok(())
}
