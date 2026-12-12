use crate::config::DependencySpec;
use crate::error::ScrapError;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const DEFAULT_JUNKYARD_BASE_URL: &str =
    "https://raw.githubusercontent.com/tanaymetry/scrap/junkyard/index";

/// Metadata for a single library stored on the `junkyard` branch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct JunkyardEntry {
    pub name: String,
    pub git: String,
    #[serde(rename = "default-tag")]
    pub default_tag: String,
    #[serde(default = "default_include_subdir")]
    pub include: String,
    #[serde(default)]
    pub sources: Vec<String>,
}

fn default_include_subdir() -> String {
    "include".to_string()
}

/// Compute Cargo-style sharded relative path for a library name in the sparse index.
///
/// - 1 char:  `1/<name>.toml`
/// - 2 chars: `2/<name>.toml`
/// - 3 chars: `3/<c1>/<name>.toml`
/// - 4+ chars: `<c1c2>/<c3c4>/<name>.toml`
pub fn index_rel_path(name: &str) -> PathBuf {
    let lower = name.to_ascii_lowercase();
    let len = lower.len();
    match len {
        0 => PathBuf::from("0.toml"),
        1 => PathBuf::from("1").join(format!("{lower}.toml")),
        2 => PathBuf::from("2").join(format!("{lower}.toml")),
        3 => PathBuf::from("3")
            .join(&lower[0..1])
            .join(format!("{lower}.toml")),
        _ => PathBuf::from(&lower[0..2])
            .join(&lower[2..4])
            .join(format!("{lower}.toml")),
    }
}

/// Global cache directory for junkyard index metadata (`~/.scrap/junkyard/index`).
pub fn junkyard_cache_dir() -> Result<PathBuf> {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .context("could not determine home directory for junkyard cache")?;
    Ok(home.join(".scrap").join("junkyard").join("index"))
}

/// Look up a library in the sparse `junkyard` branch (cached locally under `~/.scrap/junkyard/`).
pub fn lookup_junkyard(name: &str, refresh: bool) -> Result<JunkyardEntry> {
    let cache_root = junkyard_cache_dir()?;
    lookup_junkyard_with_cache(name, refresh, &cache_root, &junkyard_base_url())
}

pub(crate) fn junkyard_base_url() -> String {
    std::env::var("SCRAP_JUNKYARD_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_JUNKYARD_BASE_URL.to_string())
}

fn lookup_junkyard_with_cache(
    name: &str,
    refresh: bool,
    cache_root: &Path,
    base_url: &str,
) -> Result<JunkyardEntry> {
    let rel = index_rel_path(name);
    let cached_file = cache_root.join(&rel);

    if refresh || !cached_file.is_file() {
        let rel_url = rel.to_string_lossy().replace('\\', "/");
        let url = format!("{}/{}", base_url.trim_end_matches('/'), rel_url);
        fetch_index_entry(&url, &cached_file, name)?;
    }

    let content = fs::read_to_string(&cached_file)
        .with_context(|| format!("failed to read cached index '{}'", cached_file.display()))?;
    let entry: JunkyardEntry = toml::from_str(&content)
        .with_context(|| format!("invalid junkyard entry for '{name}'"))?;
    Ok(entry)
}

fn fetch_index_entry(url: &str, dest: &Path, name: &str) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create cache dir '{}'", parent.display()))?;
    }

    let output = Command::new("curl")
        .args(["-fsSL", url, "-o"])
        .arg(dest)
        .output()
        .context("failed to execute 'curl' to fetch junkyard index")?;

    if !output.status.success() {
        let _ = fs::remove_file(dest);
        return Err(ScrapError::UnknownDependency {
            name: name.to_string(),
        }
        .into());
    }

    Ok(())
}

/// Directory where Scrap caches cloned dependencies for a project.
pub fn deps_dir(project_root: &Path) -> PathBuf {
    project_root.join(".scrap").join("deps")
}

/// Ensure a Git repository is cloned into `.scrap/deps/<name>`.
pub fn ensure_cloned_git(
    project_root: &Path,
    name: &str,
    git_url: &str,
    tag: Option<&str>,
) -> Result<PathBuf> {
    let target = deps_dir(project_root).join(name);
    if target.exists() {
        return Ok(target);
    }

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create '{}'", parent.display()))?;
    }

    let mut cmd = Command::new("git");
    cmd.args(["clone", "--depth", "1"]);
    if let Some(t) = tag {
        cmd.args(["--branch", t]);
    }
    cmd.arg(git_url).arg(&target);

    let output = cmd
        .output()
        .context("failed to execute 'git'. Is Git installed and on your PATH?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(ScrapError::GitFailed {
            message: if stderr.is_empty() {
                format!("git clone exited with {}", output.status)
            } else {
                stderr
            },
        }
        .into());
    }

    Ok(target)
}

/// Remove a cloned dependency from `.scrap/deps/<name>` if it exists.
pub fn remove_cloned(project_root: &Path, name: &str) -> Result<()> {
    let target = deps_dir(project_root).join(name);
    if target.exists() {
        fs::remove_dir_all(&target)
            .with_context(|| format!("failed to remove '{}'", target.display()))?;
    }
    Ok(())
}

/// Resolved include directories and extra source files for all project dependencies.
#[derive(Debug, Default)]
pub struct ResolvedDeps {
    pub include_dirs: Vec<PathBuf>,
    pub source_files: Vec<PathBuf>,
}

/// Resolve include paths and any required source files for `dependencies`.
pub fn resolve_dependencies(
    project_root: &Path,
    dependencies: &BTreeMap<String, DependencySpec>,
) -> Result<ResolvedDeps> {
    let mut resolved = ResolvedDeps::default();

    for (name, dep) in dependencies {
        match dep {
            DependencySpec::Version(tag) => {
                let entry = lookup_junkyard(name, false)?;
                let dep_root = ensure_cloned_git(project_root, &entry.name, &entry.git, Some(tag))?;
                resolved
                    .include_dirs
                    .push(pick_include_dir(&dep_root, Some(&entry.include)));

                for rel_src in &entry.sources {
                    let src_path = dep_root.join(rel_src);
                    if src_path.is_file() {
                        resolved.source_files.push(src_path);
                    }
                }
            }
            DependencySpec::Git { git, tag, include } => {
                let dep_root = ensure_cloned_git(project_root, name, git, tag.as_deref())?;
                resolved
                    .include_dirs
                    .push(pick_include_dir(&dep_root, include.as_deref()));
            }
            DependencySpec::Local { path, include } => {
                let dep_root = PathBuf::from(path);
                if !dep_root.is_dir() {
                    return Err(ScrapError::LocalDependencyNotFound {
                        path: dep_root.clone(),
                    }
                    .into());
                }
                resolved
                    .include_dirs
                    .push(pick_include_dir(&dep_root, include.as_deref()));
            }
        }
    }

    Ok(resolved)
}

/// Collect include directories for already-cloned dependencies without triggering network calls.
pub fn existing_include_dirs(
    project_root: &Path,
    dependencies: &BTreeMap<String, DependencySpec>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let cache_root = junkyard_cache_dir().ok();

    for (name, dep) in dependencies {
        let (dep_root, preferred) = match dep {
            DependencySpec::Git { include, .. } => {
                let dep_root = deps_dir(project_root).join(name);
                if !dep_root.is_dir() {
                    continue;
                }
                (dep_root, include.as_deref().map(str::to_string))
            }
            DependencySpec::Version(_) => {
                let dep_root = deps_dir(project_root).join(name);
                if !dep_root.is_dir() {
                    continue;
                }
                let preferred = cache_root.as_ref().and_then(|c| {
                    let path = c.join(index_rel_path(name));
                    let raw = fs::read_to_string(path).ok()?;
                    let entry: JunkyardEntry = toml::from_str(&raw).ok()?;
                    Some(entry.include)
                });
                (dep_root, preferred)
            }
            DependencySpec::Local { path, include } => {
                let dep_root = PathBuf::from(path);
                if !dep_root.is_dir() {
                    continue;
                }
                (dep_root, include.as_deref().map(str::to_string))
            }
        };
        dirs.push(pick_include_dir(&dep_root, preferred.as_deref()));
    }

    dirs
}

fn pick_include_dir(dep_root: &Path, preferred: Option<&str>) -> PathBuf {
    if let Some(sub) = preferred {
        let candidate = dep_root.join(sub);
        if candidate.is_dir() {
            return candidate;
        }
    } else {
        let default_include = dep_root.join("include");
        if default_include.is_dir() {
            return default_include;
        }
    }
    dep_root.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("scrap_deps_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn shards_index_paths_like_cargo() {
        assert_eq!(index_rel_path("a"), PathBuf::from("1/a.toml"));
        assert_eq!(index_rel_path("ab"), PathBuf::from("2/ab.toml"));
        assert_eq!(index_rel_path("fmt"), PathBuf::from("3/f/fmt.toml"));
        assert_eq!(
            index_rel_path("nlohmann_json"),
            PathBuf::from("nl/oh/nlohmann_json.toml")
        );
        assert_eq!(index_rel_path("spdlog"), PathBuf::from("sp/dl/spdlog.toml"));
    }

    #[test]
    fn reads_cached_junkyard_entry() {
        let cache = temp_dir("cache");
        let entry_path = cache.join(index_rel_path("fmt"));
        fs::create_dir_all(entry_path.parent().unwrap()).unwrap();
        fs::write(
            &entry_path,
            r#"
name = "fmt"
git = "https://github.com/fmtlib/fmt.git"
default-tag = "11.0.2"
include = "include"
sources = ["src/format.cc", "src/os.cc"]
"#,
        )
        .unwrap();

        let entry = lookup_junkyard_with_cache("fmt", false, &cache, "https://invalid.local").unwrap();
        assert_eq!(entry.name, "fmt");
        assert_eq!(entry.default_tag, "11.0.2");
        assert_eq!(entry.sources, vec!["src/format.cc", "src/os.cc"]);

        fs::remove_dir_all(&cache).unwrap();
    }

    #[test]
    fn picks_preferred_or_default_include_dir() {
        let root = temp_dir("inc");
        let inc = root.join("include");
        fs::create_dir_all(&inc).unwrap();

        assert_eq!(pick_include_dir(&root, None), inc);
        assert_eq!(pick_include_dir(&root, Some("missing")), root);

        fs::remove_dir_all(&root).unwrap();
    }
}
