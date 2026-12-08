use crate::config::DependencySpec;
use crate::error::ScrapError;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Built-in library specification mapping a friendly name to a Git repository.
#[derive(Debug, Clone, Copy)]
pub struct LibrarySpec {
    pub name: &'static str,
    pub git_url: &'static str,
    pub default_tag: &'static str,
    pub include_subdir: &'static str,
    pub source_files: &'static [&'static str],
}

const REGISTRY: &[LibrarySpec] = &[
    LibrarySpec {
        name: "fmt",
        git_url: "https://github.com/fmtlib/fmt.git",
        default_tag: "11.0.2",
        include_subdir: "include",
        source_files: &["src/format.cc", "src/os.cc"],
    },
    LibrarySpec {
        name: "nlohmann_json",
        git_url: "https://github.com/nlohmann/json.git",
        default_tag: "v3.11.3",
        include_subdir: "include",
        source_files: &[],
    },
    LibrarySpec {
        name: "spdlog",
        git_url: "https://github.com/gabime/spdlog.git",
        default_tag: "v1.14.1",
        include_subdir: "include",
        source_files: &[],
    },
];

/// Look up a built-in library by name.
pub fn lookup_library(name: &str) -> Result<&'static LibrarySpec> {
    REGISTRY
        .iter()
        .find(|spec| spec.name == name)
        .ok_or_else(|| {
            let available = REGISTRY
                .iter()
                .map(|s| s.name)
                .collect::<Vec<_>>()
                .join(", ");
            ScrapError::UnknownDependency {
                name: name.to_string(),
                available,
            }
            .into()
        })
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
                let spec = lookup_library(name)?;
                let dep_root = ensure_cloned_git(project_root, spec.name, spec.git_url, Some(tag))?;
                resolved
                    .include_dirs
                    .push(pick_include_dir(&dep_root, Some(spec.include_subdir)));

                for rel_src in spec.source_files {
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
        }
    }

    Ok(resolved)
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

    #[test]
    fn finds_builtin_libraries() {
        assert_eq!(lookup_library("fmt").unwrap().default_tag, "11.0.2");
        assert_eq!(
            lookup_library("nlohmann_json").unwrap().default_tag,
            "v3.11.3"
        );
        assert_eq!(lookup_library("spdlog").unwrap().default_tag, "v1.14.1");
        assert!(lookup_library("unknown_lib").is_err());
    }

    #[test]
    fn picks_preferred_or_default_include_dir() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("scrap_inc_test_{nanos}"));
        let inc = root.join("include");
        fs::create_dir_all(&inc).unwrap();

        assert_eq!(pick_include_dir(&root, None), inc);
        assert_eq!(pick_include_dir(&root, Some("missing")), root);

        fs::remove_dir_all(&root).unwrap();
    }
}
