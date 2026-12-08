use crate::error::ScrapError;
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilerKind {
    Gcc,
    Clang,
    Custom,
}

#[derive(Debug, Clone)]
pub struct CompilerInfo {
    pub executable: PathBuf,
    pub kind: CompilerKind,
    pub version_line: String,
}

/// Detect a usable C++ compiler based on the `compiler` setting (`auto`, `gcc`, `clang`, or a path).
pub fn detect_compiler(setting: &str) -> Result<CompilerInfo> {
    let candidates: Vec<(PathBuf, CompilerKind)> = match setting {
        "auto" => {
            let mut list = vec![
                (PathBuf::from("g++"), CompilerKind::Gcc),
                (PathBuf::from("clang++"), CompilerKind::Clang),
            ];
            if cfg!(windows) {
                list.push((PathBuf::from(r"C:\msys64\ucrt64\bin\g++.exe"), CompilerKind::Gcc));
                list.push((PathBuf::from(r"C:\msys64\mingw64\bin\g++.exe"), CompilerKind::Gcc));
                list.push((
                    PathBuf::from(r"C:\Program Files\LLVM\bin\clang++.exe"),
                    CompilerKind::Clang,
                ));
            }
            list
        }
        "gcc" => {
            let mut list = vec![(PathBuf::from("g++"), CompilerKind::Gcc)];
            if cfg!(windows) {
                list.push((PathBuf::from(r"C:\msys64\ucrt64\bin\g++.exe"), CompilerKind::Gcc));
                list.push((PathBuf::from(r"C:\msys64\mingw64\bin\g++.exe"), CompilerKind::Gcc));
            }
            list
        }
        "clang" => {
            let mut list = vec![(PathBuf::from("clang++"), CompilerKind::Clang)];
            if cfg!(windows) {
                list.push((
                    PathBuf::from(r"C:\Program Files\LLVM\bin\clang++.exe"),
                    CompilerKind::Clang,
                ));
            }
            list
        }
        custom => vec![(PathBuf::from(custom), CompilerKind::Custom)],
    };

    for (exe, kind) in candidates {
        if let Some(version_line) = probe_compiler(&exe) {
            let resolved_kind = if kind == CompilerKind::Custom {
                infer_kind(&version_line)
            } else {
                kind
            };
            return Ok(CompilerInfo {
                executable: exe,
                kind: resolved_kind,
                version_line,
            });
        }
    }

    Err(ScrapError::CompilerNotFound {
        requested: setting.to_string(),
    }
    .into())
}

fn probe_compiler(exe: &Path) -> Option<String> {
    let output = Command::new(exe).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.lines().next().map(|s| s.trim().to_string())
}

fn infer_kind(version_line: &str) -> CompilerKind {
    let lower = version_line.to_ascii_lowercase();
    if lower.contains("clang") {
        CompilerKind::Clang
    } else if lower.contains("g++") || lower.contains("gcc") {
        CompilerKind::Gcc
    } else {
        CompilerKind::Custom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_compiler_kind_from_version_line() {
        assert_eq!(
            infer_kind("g++ (Rev2, Built by MSYS2 project) 14.2.0"),
            CompilerKind::Gcc
        );
        assert_eq!(infer_kind("clang version 18.1.8"), CompilerKind::Clang);
        assert_eq!(infer_kind("custom-cxx 1.0"), CompilerKind::Custom);
    }

    #[test]
    fn returns_error_for_missing_custom_compiler() {
        let err = detect_compiler("definitely-not-a-real-cxx-compiler-xyz").unwrap_err();
        assert!(err.to_string().contains("no suitable C++ compiler found"));
    }
}
