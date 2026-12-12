use crate::error::ScrapError;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFEST_FILE: &str = "scrap.toml";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum DependencySpec {
    Version(String),
    Git {
        git: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        tag: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        include: Option<String>,
    },
    /// A local library on the system, referenced by path.
    Local {
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        include: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub package: PackageConfig,
    #[serde(default)]
    pub dependencies: BTreeMap<String, DependencySpec>,
    #[serde(default)]
    pub settings: SettingsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageConfig {
    pub name: String,
    pub version: String,
    #[serde(rename = "cxx-standard", default = "default_cxx_standard")]
    pub cxx_standard: String,
    #[serde(default = "default_compiler")]
    pub compiler: String,
    #[serde(rename = "opt-level", default = "default_opt_level")]
    pub opt_level: String,
    #[serde(default = "default_warnings")]
    pub warnings: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SettingsConfig {
    #[serde(default)]
    pub verbose: bool,
    #[serde(default = "default_true")]
    pub parallel: bool,
    /// Skip rebuild when nothing changed (build cache). Can be overridden with `--no-cache`.
    #[serde(default = "default_true")]
    pub build_cache: bool,
    #[serde(rename = "target-dir", default = "default_target_dir")]
    pub target_dir: String,
}

impl Default for SettingsConfig {
    fn default() -> Self {
        Self {
            verbose: false,
            parallel: true,
            build_cache: true,
            target_dir: default_target_dir(),
        }
    }
}

fn default_cxx_standard() -> String {
    "c++20".to_string()
}
fn default_compiler() -> String {
    "auto".to_string()
}
fn default_opt_level() -> String {
    "2".to_string()
}
fn default_warnings() -> String {
    "all".to_string()
}
fn default_true() -> bool {
    true
}
fn default_target_dir() -> String {
    "target".to_string()
}

/// Walk up from `start` to locate the directory containing `scrap.toml`.
pub fn find_project_root(start: &Path) -> Result<PathBuf> {
    let mut current = Some(start);
    while let Some(dir) = current {
        if dir.join(MANIFEST_FILE).is_file() {
            return Ok(dir.to_path_buf());
        }
        current = dir.parent();
    }
    Err(ScrapError::ManifestNotFound.into())
}

impl Manifest {
    /// Load `scrap.toml` from `project_root`.
    pub fn load(project_root: &Path) -> Result<Self> {
        let path = project_root.join(MANIFEST_FILE);
        let content = fs::read_to_string(&path)
            .with_context(|| format!("failed to read '{}'", path.display()))?;
        let manifest: Self = toml::from_str(&content)
            .with_context(|| format!("failed to parse '{}'", path.display()))?;
        Ok(manifest)
    }

    /// Save `scrap.toml` to `project_root`.
    pub fn save(&self, project_root: &Path) -> Result<()> {
        let path = project_root.join(MANIFEST_FILE);
        let content = toml::to_string_pretty(self).context("failed to serialize scrap.toml")?;
        fs::write(&path, content)
            .with_context(|| format!("failed to write '{}'", path.display()))?;
        Ok(())
    }

    /// Read a configuration value by key (supports optional `package.` / `settings.` prefix).
    pub fn get_key(&self, key: &str) -> Result<String> {
        let normalized = normalize_key(key);
        match normalized {
            "name" => Ok(self.package.name.clone()),
            "version" => Ok(self.package.version.clone()),
            "cxx-standard" => Ok(self.package.cxx_standard.clone()),
            "compiler" => Ok(self.package.compiler.clone()),
            "opt-level" => Ok(self.package.opt_level.clone()),
            "warnings" => Ok(self.package.warnings.clone()),
            "verbose" => Ok(self.settings.verbose.to_string()),
            "parallel" => Ok(self.settings.parallel.to_string()),
            "build-cache" => Ok(self.settings.build_cache.to_string()),
            "target-dir" => Ok(self.settings.target_dir.clone()),
            _ => Err(ScrapError::UnknownConfigKey {
                key: key.to_string(),
            }
            .into()),
        }
    }

    /// Validate and update a configuration value by key.
    pub fn set_key(&mut self, key: &str, value: &str) -> Result<()> {
        let normalized = normalize_key(key);
        match normalized {
            "name" => {
                require_non_empty(key, value)?;
                self.package.name = value.to_string();
            }
            "version" => {
                require_non_empty(key, value)?;
                self.package.version = value.to_string();
            }
            "cxx-standard" => {
                if !matches!(value, "c++17" | "c++20" | "c++23") {
                    return Err(ScrapError::InvalidConfigValue {
                        key: key.to_string(),
                        value: value.to_string(),
                        reason: "expected one of: c++17, c++20, c++23".to_string(),
                    }
                    .into());
                }
                self.package.cxx_standard = value.to_string();
            }
            "compiler" => {
                require_non_empty(key, value)?;
                self.package.compiler = value.to_string();
            }
            "opt-level" => {
                if !matches!(value, "0" | "1" | "2" | "3" | "s" | "fast" | "g") {
                    return Err(ScrapError::InvalidConfigValue {
                        key: key.to_string(),
                        value: value.to_string(),
                        reason: "expected one of: 0, 1, 2, 3, s, fast, g".to_string(),
                    }
                    .into());
                }
                self.package.opt_level = value.to_string();
            }
            "warnings" => {
                if !matches!(value, "none" | "all" | "as-errors") {
                    return Err(ScrapError::InvalidConfigValue {
                        key: key.to_string(),
                        value: value.to_string(),
                        reason: "expected one of: none, all, as-errors".to_string(),
                    }
                    .into());
                }
                self.package.warnings = value.to_string();
            }
            "verbose" => {
                self.settings.verbose = parse_bool(key, value)?;
            }
            "parallel" => {
                self.settings.parallel = parse_bool(key, value)?;
            }
            "build-cache" => {
                self.settings.build_cache = parse_bool(key, value)?;
            }
            "target-dir" => {
                require_non_empty(key, value)?;
                self.settings.target_dir = value.to_string();
            }
            _ => {
                return Err(ScrapError::UnknownConfigKey {
                    key: key.to_string(),
                }
                .into());
            }
        }
        Ok(())
    }
}

fn normalize_key(key: &str) -> &str {
    key.strip_prefix("package.")
        .or_else(|| key.strip_prefix("settings."))
        .unwrap_or(key)
}

fn require_non_empty(key: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(ScrapError::InvalidConfigValue {
            key: key.to_string(),
            value: value.to_string(),
            reason: "value cannot be empty".to_string(),
        }
        .into());
    }
    Ok(())
}

fn parse_bool(key: &str, value: &str) -> Result<bool> {
    match value {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ScrapError::InvalidConfigValue {
            key: key.to_string(),
            value: value.to_string(),
            reason: "expected 'true' or 'false'".to_string(),
        }
        .into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> Manifest {
        let raw = r#"
[package]
name = "demo"
version = "0.1.0"
cxx-standard = "c++20"
compiler = "auto"
opt-level = "2"
warnings = "all"

[dependencies]

[settings]
verbose = false
parallel = true
target-dir = "target"
"#;
        toml::from_str(raw).unwrap()
    }

    #[test]
    fn gets_and_sets_valid_keys() {
        let mut m = sample_manifest();
        assert_eq!(m.get_key("cxx-standard").unwrap(), "c++20");
        assert_eq!(m.get_key("settings.verbose").unwrap(), "false");

        m.set_key("cxx-standard", "c++23").unwrap();
        m.set_key("verbose", "true").unwrap();
        m.set_key("warnings", "as-errors").unwrap();

        assert_eq!(m.get_key("cxx-standard").unwrap(), "c++23");
        assert_eq!(m.get_key("verbose").unwrap(), "true");
        assert_eq!(m.get_key("warnings").unwrap(), "as-errors");
    }

    #[test]
    fn rejects_invalid_key_or_value() {
        let mut m = sample_manifest();
        assert!(m.get_key("nonexistent").is_err());
        assert!(m.set_key("cxx-standard", "c++98").is_err());
        assert!(m.set_key("warnings", "strict").is_err());
        assert!(m.set_key("verbose", "yes").is_err());
    }

    #[test]
    fn parses_builtin_and_custom_git_dependencies() {
        let raw = r#"
[package]
name = "demo"
version = "0.1.0"

[dependencies]
fmt = "11.0.2"
catch2 = { git = "https://github.com/catchorg/Catch2.git", tag = "v3.7.1", include = "src" }
"#;
        let parsed: Manifest = toml::from_str(raw).unwrap();
        assert_eq!(
            parsed.dependencies.get("fmt"),
            Some(&DependencySpec::Version("11.0.2".to_string()))
        );
        assert_eq!(
            parsed.dependencies.get("catch2"),
            Some(&DependencySpec::Git {
                git: "https://github.com/catchorg/Catch2.git".to_string(),
                tag: Some("v3.7.1".to_string()),
                include: Some("src".to_string()),
            })
        );
    }
}
