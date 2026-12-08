use crate::compile_db;
use crate::config::Manifest;
use crate::error::ScrapError;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::fs;
use std::path::{Path, PathBuf};

/// Execute the `scrap new <name>` command in the current working directory.
pub fn execute(name: &str) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    create_project(&cwd, name)
}

/// Create a new Scrap project inside `base_dir/name`.
pub fn create_project(base_dir: &Path, name: &str) -> Result<()> {
    validate_project_name(name)?;

    let project_dir = base_dir.join(name);
    ensure_target_dir_available(&project_dir)?;

    let pb = ui::spinner(&format!("Scaffolding project '{}'...", name));

    let src_dir = project_dir.join("src");
    let internal_dir = project_dir.join(".scrap");

    fs::create_dir_all(&src_dir)
        .with_context(|| format!("failed to create directory '{}'", src_dir.display()))?;
    fs::create_dir_all(&internal_dir)
        .with_context(|| format!("failed to create directory '{}'", internal_dir.display()))?;

    let manifest_path = project_dir.join("scrap.toml");
    fs::write(&manifest_path, default_manifest(name))
        .with_context(|| format!("failed to write '{}'", manifest_path.display()))?;

    let main_cpp_path = src_dir.join("main.cpp");
    fs::write(&main_cpp_path, default_main_cpp(name))
        .with_context(|| format!("failed to write '{}'", main_cpp_path.display()))?;

    if let Ok(manifest) = Manifest::load(&project_dir) {
        let _ = compile_db::sync(&project_dir, &manifest, None);
    }

    pb.finish_and_clear();

    ui::success(&format!("Created C++ project '{}'", name));
    ui::step("Created", &format!("{}/scrap.toml", name));
    ui::step("Created", &format!("{}/src/main.cpp", name));
    ui::step("Created", &format!("{}/.scrap/", name));
    println!();
    ui::hint(&format!("cd {}", name.cyan()));
    ui::hint("scrap build");
    ui::hint("scrap run");

    Ok(())
}

/// Validate that `name` is a safe, valid Scrap project name.
fn validate_project_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(ScrapError::InvalidProjectName {
            name: name.to_string(),
            reason: "name cannot be empty".to_string(),
        }
        .into());
    }

    if !name
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(ScrapError::InvalidProjectName {
            name: name.to_string(),
            reason: "must start with a letter, digit, or '_'".to_string(),
        }
        .into());
    }

    if let Some(bad) = name
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || *c == '-' || *c == '_'))
    {
        return Err(ScrapError::InvalidProjectName {
            name: name.to_string(),
            reason: format!("character '{bad}' is not allowed (use letters, digits, '-', or '_')"),
        }
        .into());
    }

    Ok(())
}

/// Ensure the target directory does not exist or is completely empty.
fn ensure_target_dir_available(path: &PathBuf) -> Result<()> {
    if path.exists() {
        let is_empty = path.is_dir()
            && fs::read_dir(path)
                .with_context(|| format!("failed to read directory '{}'", path.display()))?
                .next()
                .is_none();

        if !is_empty {
            return Err(ScrapError::DirectoryAlreadyExists { path: path.clone() }.into());
        }
    }
    Ok(())
}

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
target-dir = "target"
"#
    )
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_test_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("scrap_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn validates_project_names() {
        assert!(validate_project_name("myapp").is_ok());
        assert!(validate_project_name("my_app-2").is_ok());
        assert!(validate_project_name("").is_err());
        assert!(validate_project_name("-bad").is_err());
        assert!(validate_project_name("bad/name").is_err());
        assert!(validate_project_name("bad name").is_err());
    }

    #[test]
    fn creates_expected_project_structure() {
        let base = temp_test_dir("create");
        create_project(&base, "demo").unwrap();

        let root = base.join("demo");
        assert!(root.join("scrap.toml").is_file());
        assert!(root.join("src").join("main.cpp").is_file());
        assert!(root.join(".scrap").is_dir());

        let toml_content = fs::read_to_string(root.join("scrap.toml")).unwrap();
        assert!(toml_content.contains("name = \"demo\""));
        assert!(toml_content.contains("cxx-standard = \"c++20\""));

        let cpp_content = fs::read_to_string(root.join("src").join("main.cpp")).unwrap();
        assert!(cpp_content.contains("Hello, demo!"));

        fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn rejects_existing_non_empty_directory() {
        let base = temp_test_dir("exists");
        let existing = base.join("demo");
        fs::create_dir_all(&existing).unwrap();
        fs::write(existing.join("file.txt"), "hi").unwrap();

        let err = create_project(&base, "demo").unwrap_err();
        assert!(err.to_string().contains("already exists"));

        fs::remove_dir_all(&base).unwrap();
    }
}
