use crate::config::{Manifest, find_project_root};
use crate::error::ScrapError;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::path::PathBuf;
use std::process::Command;

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let manifest = Manifest::load(&root)?;

    let target_dir = root.join(&manifest.settings.target_dir);
    let exe_name = if cfg!(windows) {
        format!("{}.exe", manifest.package.name)
    } else {
        manifest.package.name.clone()
    };
    let exe = target_dir.join(exe_name);

    if !exe.is_file() {
        return Err(ScrapError::NoBuiltBinary { path: exe }.into());
    }

    ui_executing(&exe);

    let status = Command::new(&exe)
        .current_dir(&root)
        .status()
        .with_context(|| format!("failed to run '{}'", exe.display()))?;

    if !status.success() {
        return Err(ScrapError::RunFailed {
            code: status.code().unwrap_or(1),
        }
        .into());
    }

    Ok(())
}

fn ui_executing(exe: &PathBuf) {
    println!(
        "{} {}",
        "→".cyan(),
        format!("Running '{}'", exe.display()).bold()
    );
}
