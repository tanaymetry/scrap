use crate::config::{DependencySpec, Manifest, find_project_root};
use anyhow::{Context, Result};
use owo_colors::OwoColorize;

pub fn execute() -> Result<()> {
    let cwd = std::env::current_dir().context("failed to determine current working directory")?;
    let root = find_project_root(&cwd)?;
    let manifest = Manifest::load(&root)?;

    println!(
        "{} {} {}",
        manifest.package.name.green().bold(),
        format!("v{}", manifest.package.version).dimmed(),
        format!("({})", root.display()).dimmed()
    );
    println!("  {:<15} {}", "cxx-standard:", manifest.package.cxx_standard.cyan());
    println!("  {:<15} {}", "compiler:", manifest.package.compiler.cyan());
    println!("  {:<15} {}", "opt-level:", manifest.package.opt_level.cyan());
    println!("  {:<15} {}", "warnings:", manifest.package.warnings.cyan());
    println!("  {:<15} {}", "target-dir:", manifest.settings.target_dir.cyan());
    println!(
        "  {:<15} verbose={}, parallel={}",
        "settings:", manifest.settings.verbose, manifest.settings.parallel
    );

    if manifest.dependencies.is_empty() {
        println!("  {:<15} {}", "dependencies:", "none".dimmed());
    } else {
        println!("  {}", "dependencies:".bold());
        for (name, dep) in &manifest.dependencies {
            match dep {
                DependencySpec::Version(ver) => {
                    println!("    - {} {}", name.cyan(), ver.dimmed());
                }
                DependencySpec::Git { git, tag, .. } => {
                    let tag_str = tag.as_deref().unwrap_or("default");
                    println!(
                        "    - {} {}",
                        name.cyan(),
                        format!("(git: {git} @ {tag_str})").dimmed()
                    );
                }
                DependencySpec::Local { path, .. } => {
                    println!(
                        "    - {} {}",
                        name.cyan(),
                        format!("(local: {path})").dimmed()
                    );
                }
            }
        }
    }

    Ok(())
}
