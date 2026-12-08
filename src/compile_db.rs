use crate::compiler;
use crate::config::Manifest;
use crate::deps;
use anyhow::{Context, Result};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// Generate `compile_commands.json` in `project_root` so VS Code (`clangd`, `cpptools`)
/// and other C++ LSPs see `-std`, warning flags, and `-I` dependency include paths.
pub fn sync(project_root: &Path, manifest: &Manifest, compiler_override: Option<&Path>) -> Result<()> {
    let src_dir = project_root.join("src");
    let sources = collect_cpp_sources(&src_dir)?;

    let compiler_exe = match compiler_override {
        Some(path) => path.display().to_string(),
        None => match compiler::detect_compiler(&manifest.package.compiler) {
            Ok(info) => info.executable.display().to_string(),
            Err(_) => fallback_compiler_name(&manifest.package.compiler).to_string(),
        },
    };

    let include_dirs = deps::existing_include_dirs(project_root, &manifest.dependencies);

    let mut base_args = vec![
        compiler_exe,
        format!("-std={}", manifest.package.cxx_standard),
        format!("-O{}", manifest.package.opt_level),
    ];

    match manifest.package.warnings.as_str() {
        "none" => base_args.push("-w".to_string()),
        "all" => {
            base_args.push("-Wall".to_string());
            base_args.push("-Wextra".to_string());
        }
        "as-errors" => {
            base_args.push("-Wall".to_string());
            base_args.push("-Wextra".to_string());
            base_args.push("-Werror".to_string());
        }
        _ => {}
    }

    for inc in include_dirs {
        base_args.push(format!("-I{}", inc.display()));
    }

    let dir_str = project_root.display().to_string();
    let mut json = String::from("[\n");

    for (idx, file) in sources.iter().enumerate() {
        let file_str = file.display().to_string();
        let mut args = base_args.clone();
        args.push("-c".to_string());
        args.push(file_str.clone());

        if idx > 0 {
            json.push_str(",\n");
        }
        let _ = writeln!(json, "  {{");
        let _ = writeln!(json, "    \"directory\": \"{}\",", json_escape(&dir_str));
        let _ = writeln!(json, "    \"file\": \"{}\",", json_escape(&file_str));
        json.push_str("    \"arguments\": [");
        for (a_idx, arg) in args.iter().enumerate() {
            if a_idx > 0 {
                json.push_str(", ");
            }
            let _ = write!(json, "\"{}\"", json_escape(arg));
        }
        json.push_str("]\n  }");
    }

    json.push_str("\n]\n");

    let out_path = project_root.join("compile_commands.json");
    fs::write(&out_path, json)
        .with_context(|| format!("failed to write '{}'", out_path.display()))?;
    Ok(())
}

fn fallback_compiler_name(setting: &str) -> &str {
    match setting {
        "clang" => "clang++",
        "auto" | "gcc" => "g++",
        custom => custom,
    }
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
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("cpp" | "cc" | "cxx")
        ) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn generates_valid_compile_commands_with_dep_includes() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("scrap_cdb_{nanos}"));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join(".scrap/deps/fmt/include")).unwrap();
        fs::write(root.join("src/main.cpp"), "int main() { return 0; }\n").unwrap();
        fs::write(
            root.join("scrap.toml"),
            r#"
[package]
name = "demo"
version = "0.1.0"
cxx-standard = "c++20"

[dependencies]
fmt = "11.0.2"
"#,
        )
        .unwrap();

        let manifest = Manifest::load(&root).unwrap();
        sync(&root, &manifest, Some(Path::new("g++"))).unwrap();

        let cdb = fs::read_to_string(root.join("compile_commands.json")).unwrap();
        assert!(cdb.contains("\"-std=c++20\""));
        assert!(cdb.contains("fmt"));
        assert!(cdb.contains("main.cpp"));

        fs::remove_dir_all(&root).unwrap();
    }
}
