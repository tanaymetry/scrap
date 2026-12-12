use crate::config::{DependencySpec, Manifest};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const CACHE_FILE: &str = "build_cache.toml";

/// Persistent record of the last successful build, stored in `.scrap/build_cache.toml`.
#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct BuildCache {
    /// Fingerprint of the sources and build configuration at last build time.
    pub fingerprint: String,
    /// Path (relative to project root) of the binary produced by the last build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary: Option<String>,
}

/// Directory holding Scrap's per-project cache (`.scrap/`).
pub fn cache_dir(project_root: &Path) -> PathBuf {
    project_root.join(".scrap")
}

/// Path to the build cache file for a project.
pub fn cache_file(project_root: &Path) -> PathBuf {
    cache_dir(project_root).join(CACHE_FILE)
}

/// Load the build cache for `project_root`, returning a default if absent.
pub fn load(project_root: &Path) -> Result<BuildCache> {
    let path = cache_file(project_root);
    if !path.is_file() {
        return Ok(BuildCache::default());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("failed to read '{}'", path.display()))?;
    let cache: BuildCache = toml::from_str(&content)
        .with_context(|| format!("invalid build cache '{}'", path.display()))?;
    Ok(cache)
}

/// Save the build cache for `project_root`.
pub fn save(project_root: &Path, cache: &BuildCache) -> Result<()> {
    let dir = cache_dir(project_root);
    fs::create_dir_all(&dir)
        .with_context(|| format!("failed to create '{}'", dir.display()))?;
    let content = toml::to_string_pretty(cache).context("failed to serialize build cache")?;
    fs::write(cache_file(project_root), content)
        .with_context(|| format!("failed to write '{}'", cache_file(project_root).display()))?;
    Ok(())
}

/// Stable FNV-1a 64-bit hash of `s`, mixed into `hash`.
fn fnv1a_hex(s: &str, hash: &mut u64) {
    for b in s.bytes() {
        *hash ^= b as u64;
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}

/// Serialize a `DependencySpec` to a deterministic string without using toml::to_string
/// (which can panic on `Option::None` fields with untagged enums).
fn dep_spec_string(dep: &DependencySpec) -> String {
    match dep {
        DependencySpec::Version(v) => format!("version = \"{}\"", v),
        DependencySpec::Git { git, tag, include } => {
            let mut s = format!("git = \"{}\"", git);
            if let Some(t) = tag {
                s.push_str(&format!(", tag = \"{}\"", t));
            }
            if let Some(i) = include {
                s.push_str(&format!(", include = \"{}\"", i));
            }
            s
        }
        DependencySpec::Local { path, include } => {
            let mut s = format!("path = \"{}\"", path);
            if let Some(i) = include {
                s.push_str(&format!(", include = \"{}\"", i));
            }
            s
        }
    }
}

/// Compute a stable fingerprint describing everything that affects the build output.
///
/// This includes the build-relevant manifest configuration, the dependency
/// specifications, and every source file's path and contents. Any change to
/// these produces a different fingerprint, which invalidates the build cache.
pub fn fingerprint(manifest: &Manifest, sources: &[PathBuf]) -> Result<String> {
    let mut hash: u64 = 0xcbf29ce484222325;

    // Build-relevant package configuration.
    for field in [
        &manifest.package.cxx_standard,
        &manifest.package.opt_level,
        &manifest.package.warnings,
        &manifest.package.compiler,
        &manifest.settings.target_dir,
    ] {
        fnv1a_hex(field, &mut hash);
    }

    // Dependency specifications: adding/removing/changing a dep invalidates the cache.
    let mut dep_specs: BTreeMap<String, String> = BTreeMap::new();
    for (name, dep) in &manifest.dependencies {
        dep_specs.insert(name.clone(), dep_spec_string(dep));
    }
    for (name, spec) in dep_specs {
        fnv1a_hex(&name, &mut hash);
        fnv1a_hex(&spec, &mut hash);
    }

    // Source file paths and contents.
    for src in sources {
        fnv1a_hex(&src.to_string_lossy(), &mut hash);
        if let Ok(content) = fs::read_to_string(src) {
            fnv1a_hex(&content, &mut hash);
        }
    }

    Ok(format!("{hash:016x}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SettingsConfig;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("scrap_cache_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_manifest() -> Manifest {
        Manifest {
            package: crate::config::PackageConfig {
                name: "demo".to_string(),
                version: "0.1.0".to_string(),
                cxx_standard: "c++20".to_string(),
                compiler: "gcc".to_string(),
                opt_level: "2".to_string(),
                warnings: "all".to_string(),
            },
            dependencies: Default::default(),
            settings: SettingsConfig::default(),
        }
    }

    #[test]
    fn fingerprint_changes_when_source_content_changes() {
        let root = temp_dir("fingerprint");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.cpp"), "int main() { return 0; }\n").unwrap();

        let manifest = sample_manifest();
        let sources = vec![root.join("src/main.cpp")];
        let first = fingerprint(&manifest, &sources).unwrap();

        fs::write(root.join("src/main.cpp"), "int main() { return 1; }\n").unwrap();
        let second = fingerprint(&manifest, &sources).unwrap();

        assert_ne!(first, second);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn fingerprint_is_stable_for_identical_input() {
        let manifest = sample_manifest();
        let sources = vec![PathBuf::from("src/main.cpp")];
        let first = fingerprint(&manifest, &sources).unwrap();
        let second = fingerprint(&manifest, &sources).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn cache_roundtrip() {
        let root = temp_dir("cache_roundtrip");
        let cache = BuildCache {
            fingerprint: "deadbeef".to_string(),
            binary: Some("target/demo".to_string()),
        };
        save(&root, &cache).unwrap();
        let loaded = load(&root).unwrap();
        assert_eq!(loaded.fingerprint, "deadbeef");
        assert_eq!(loaded.binary, Some("target/demo".to_string()));
        fs::remove_dir_all(&root).unwrap();
    }
}
