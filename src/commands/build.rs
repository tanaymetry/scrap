use crate::compile_db;
use crate::compiler::{self, CompilerInfo};
use crate::config::{Manifest, find_project_root};
use crate::deps::{self, ResolvedDeps};
use crate::error::ScrapError;
use crate::ui;
use anyhow::{Context, Result};
use owo_colors::OwoColorize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    build_project(&root)?;
    Ok(())
}

/// Compile the Scrap project at `root` and return the path to the built executable.
pub fn build_project(root: &Path) -> Result<PathBuf> {
    let started = Instant::now();
    let manifest = Manifest::load(root)?;
    let compiler = compiler::detect_compiler(&manifest.package.compiler)?;

    let src_dir = root.join("src");
    let mut sources = collect_cpp_sources(&src_dir)?;
    if sources.is_empty() {
        return Err(ScrapError::NoSourceFiles { dir: src_dir }.into());
    }

    let resolved_deps = deps::resolve_dependencies(root, &manifest.dependencies)?;
    sources.extend(resolved_deps.source_files.iter().cloned());
    compile_db::sync(root, &manifest, Some(&compiler.executable))?;

    let target_dir = root.join(&manifest.settings.target_dir);
    fs::create_dir_all(&target_dir)
        .with_context(|| format!("failed to create target directory '{}'", target_dir.display()))?;

    let exe_name = if cfg!(windows) {
        format!("{}.exe", manifest.package.name)
    } else {
        manifest.package.name.clone()
    };
    let output_path = target_dir.join(exe_name);

    let args = build_compiler_args(&manifest, &sources, &resolved_deps, &output_path);

    if manifest.settings.verbose {
        ui::hint(&format!(
            "{} {}",
            compiler.executable.display(),
            args.join(" ")
        ));
    }

    let pb = ui::spinner(&format!(
        "Compiling {} ({})...",
        manifest.package.name,
        compiler_label(&compiler)
    ));

    let output = Command::new(&compiler.executable)
        .args(&args)
        .current_dir(root)
        .output()
        .with_context(|| {
            format!(
                "failed to invoke compiler '{}'",
                compiler.executable.display()
            )
        })?;

    pb.finish_and_clear();

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.trim().is_empty() {
            eprintln!("{stderr}");
        }
        return Err(ScrapError::BuildFailed {
            code: output.status.code().unwrap_or(1),
        }
        .into());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        eprintln!("{stderr}");
    }

    let elapsed = started.elapsed().as_secs_f32();
    ui::success(&format!(
        "Built {} in {:.2}s",
        output_path
            .strip_prefix(root)
            .unwrap_or(&output_path)
            .display()
            .to_string()
            .cyan()
            .bold(),
        elapsed
    ));

    Ok(output_path)
}

fn compiler_label(compiler: &CompilerInfo) -> &str {
    match compiler.kind {
        compiler::CompilerKind::Gcc => "g++",
        compiler::CompilerKind::Clang => "clang++",
        compiler::CompilerKind::Custom => &compiler.version_line,
    }
}

fn build_compiler_args(
    manifest: &Manifest,
    sources: &[PathBuf],
    resolved_deps: &ResolvedDeps,
    output_path: &Path,
) -> Vec<String> {
    let mut args = vec![
        format!("-std={}", manifest.package.cxx_standard),
        format!("-O{}", manifest.package.opt_level),
    ];

    match manifest.package.warnings.as_str() {
        "none" => args.push("-w".to_string()),
        "all" => {
            args.push("-Wall".to_string());
            args.push("-Wextra".to_string());
        }
        "as-errors" => {
            args.push("-Wall".to_string());
            args.push("-Wextra".to_string());
            args.push("-Werror".to_string());
        }
        _ => {}
    }

    for inc in &resolved_deps.include_dirs {
        args.push(format!("-I{}", inc.display()));
    }

    for src in sources {
        args.push(src.display().to_string());
    }

    args.push("-o".to_string());
    args.push(output_path.display().to_string());
    args
}

fn collect_cpp_sources(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !dir.is_dir() {
        return Ok(files);
    }

    for entry in fs::read_dir(dir).with_context(|| format!("failed to read '{}'", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            files.extend(collect_cpp_sources(&path)?);
        } else if is_cpp_source(&path) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn is_cpp_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("cpp" | "cc" | "cxx")
    )
}
