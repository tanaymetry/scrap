use crate::compile_db;
use crate::config::{DependencySpec, Manifest, find_project_root};
use crate::deps;
use crate::ui;
use anyhow::{Context, Result, bail};
use owo_colors::OwoColorize;
use std::path::PathBuf;

pub fn execute(
    libraries: &[String],
    git: Option<&str>,
    local: Option<&str>,
    tag: Option<&str>,
    include: Option<&str>,
    refresh: bool,
) -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let mut manifest = Manifest::load(&root)?;

    if local.is_some() && git.is_some() {
        bail!("'--local' and '--git' cannot be used together");
    }

    if let Some(local_path) = local {
        if libraries.len() > 1 {
            bail!("'--local' can only be used with a single library name");
        }
        // Derive a library name from the local path when none is given.
        let library = libraries.first().cloned().unwrap_or_else(|| derive_name_from_path(local_path));
        let local_root = PathBuf::from(local_path);
        if !local_root.is_dir() {
            bail!("local library path '{}' does not exist or is not a directory", local_path);
        }
        let label = format!("Adding local library '{}' ({})...", library, local_path);
        let pb = ui::spinner(&label);
        pb.finish_and_clear();

        manifest.dependencies.insert(
            library.clone(),
            DependencySpec::Local {
                path: local_path.to_string(),
                include: include.map(ToString::to_string),
            },
        );
        manifest.save(&root)?;
        compile_db::sync(&root, &manifest, None)?;

        ui::success(&format!(
            "Added {} {}",
            library.cyan().bold(),
            format!("(local: {local_path})").dimmed()
        ));
        return Ok(());
    }

    if git.is_some() && libraries.len() > 1 {
        bail!("'--git' can only be used with a single library name");
    }

    if let Some(git_url) = git {
        // Derive a library name from the repository URL when none is given.
        let library = libraries.first().cloned().unwrap_or_else(|| derive_name_from_git(git_url));
        let label = match tag {
            Some(t) => format!("Fetching {} ({} @ {})...", library, git_url, t),
            None => format!("Fetching {} ({})...", library, git_url),
        };
        let pb = ui::spinner(&label);
        deps::ensure_cloned_git(&root, &library, git_url, tag)?;
        pb.finish_and_clear();

        manifest.dependencies.insert(
            library.clone(),
            DependencySpec::Git {
                git: git_url.to_string(),
                tag: tag.map(ToString::to_string),
                include: include.map(ToString::to_string),
            },
        );
        manifest.save(&root)?;
        compile_db::sync(&root, &manifest, None)?;

        ui::success(&format!(
            "Added {} {}",
            library.cyan().bold(),
            format!("(git: {git_url})").dimmed()
        ));
        return Ok(());
    }

    if libraries.is_empty() {
        bail!("no library name provided (use `scrap add <name>`, `scrap add --git <url>`, or `scrap add --local <path>`)");
    }

    for library in libraries {
        let pb = ui::spinner(&format!("Looking up '{}' in junkyard...", library));
        let entry = deps::lookup_junkyard(library, refresh)?;
        let resolved_tag = tag
            .map(ToString::to_string)
            .or_else(|| match manifest.dependencies.get(&entry.name) {
                Some(DependencySpec::Version(v)) => Some(v.clone()),
                _ => None,
            })
            .unwrap_or_else(|| entry.default_tag.clone());

        pb.set_message(format!("Fetching {} ({})...", entry.name, resolved_tag));
        deps::ensure_cloned_git(&root, &entry.name, &entry.git, Some(&resolved_tag))?;
        pb.finish_and_clear();

        manifest.dependencies.insert(
            entry.name.clone(),
            DependencySpec::Version(resolved_tag.clone()),
        );

        ui::success(&format!(
            "Added {} {}",
            entry.name.cyan().bold(),
            resolved_tag.dimmed()
        ));
    }

    manifest.save(&root)?;
    compile_db::sync(&root, &manifest, None)?;
    Ok(())
}

/// Derive a short library name from a Git repository URL.
///
/// e.g. `https://github.com/catchorg/Catch2.git` → `catch2`
fn derive_name_from_git(git_url: &str) -> String {
    let name = git_url
        .trim_end_matches(".git")
        .rsplit('/')
        .next()
        .unwrap_or(git_url)
        .to_ascii_lowercase();
    if name.is_empty() {
        "library".to_string()
    } else {
        name
    }
}

/// Derive a library name from a local path.
///
/// e.g. `/home/user/libs/mylib` → `mylib`
fn derive_name_from_path(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("library")
        .to_ascii_lowercase()
}
