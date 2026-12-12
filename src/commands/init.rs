use crate::compile_db;
use crate::config::Manifest;
use crate::error::ScrapError;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::fs;
use std::path::{Path, PathBuf};

/// Execute the `scrap init` command in the current working directory.
pub fn execute(name: Option<&str>) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let project_name = match name {
        Some(n) => n.to_string(),
        None => cwd
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_string(),
    };

    // Validate that the current directory doesn't already have a scrap.toml
    let manifest_path = cwd.join("scrap.toml");
    if manifest_path.is_file() {
        return Err(ScrapError::DirectoryAlreadyExists { path: manifest_path }.into());
    }

    let pb = ui::spinner(&format!("Initializing Scrap project '{}'...", project_name));

    let src_dir = cwd.join("src");
    let internal_dir = cwd.join(".scrap");

    // Create directories only if they don't exist
    if !src_dir.is_dir() {
        fs::create_dir_all(&src_dir)
            .with_context(|| format!("failed to create directory '{}'", src_dir.display()))?;
    }
    if !internal_dir.is_dir() {
        fs::create_dir_all(&internal_dir)
            .with_context(|| format!("failed to create directory '{}'", internal_dir.display()))?;
    }

    // Write scrap.toml only if it doesn't exist (already checked above)
    fs::write(&manifest_path, default_manifest(&project_name))
        .with_context(|| format!("failed to write '{}'", manifest_path.display()))?;

    // Write src/main.cpp only if it doesn't exist
    let main_cpp_path = src_dir.join("main.cpp");
    if !main_cpp_path.is_file() {
        fs::write(&main_cpp_path, default_main_cpp(&project_name))
            .with_context(|| format!("failed to write '{}'", main_cpp_path.display()))?;
    }

    // Sync compile_db if manifest loads
    if let Ok(manifest) = Manifest::load(&cwd) {
        let _ = compile_db::sync(&cwd, &manifest, None);
    }

    pb.finish_and_clear();

    ui::success(&format!("Initialized Scrap project '{}'", project_name));
    if src_dir.join("main.cpp").is_file() {
        ui::step("Initialized", &format!("{}/scrap.toml", project_name));
    }
    ui::step("Initialized", &format!("{}/src/main.cpp", project_name));
    ui::step("Initialized", &format!("{}/.scrap/", project_name));
    println!();
    ui::hint("scrap build");
    ui::hint("scrap run");

    Ok(())
}

/// Default scrap.toml content for `scrap init`.
fn default_manifest(name: &str) -> String {
    format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
cxx-standard = "c++20"          # c++17 | c++20 | c++23
compiler = "auto"               # auto | gcc | clang | path
opt-level = "2"
warnings = "all"                # none | all | as-errors

[dependencies]

[settings]
verbose = false
parallel = true
build-cache = true
target-dir = "target"
"#
    )
}

/// Default main.cpp content for `scrap init`.
fn default_main_cpp(name: &str) -> String {
    format!(
        r#"#include <iostream>

int main() {{
    std::cout << "Hello, {name}!" << std::endl;
    return 0;
}}
"#
    )
}
