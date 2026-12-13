<div align="center">

![banner](./banner_dark.png)

[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![C++17 / 20 / 23](https://img.shields.io/badge/C%2B%2B-17%20%7C%2020%20%7C%2023-00599C?style=flat-square&logo=cplusplus)](https://isocpp.org/)
[![License: MIT](https://img.shields.io/github/license/tanaymetry/scrap?style=flat-square)](LICENSE)
[![GitHub Issues](https://img.shields.io/github/issues/tanaymetry/scrap?style=flat-square)](https://github.com/tanaymetry/scrap/issues)
[![Status: Active](https://img.shields.io/badge/status-active%20v0.3.0-brightgreen?style=flat-square)](#)

</div>

## Why Scrap?

C++ is fast. Setting up a C++ project shouldn't take half an afternoon.

Scrap gives you a Cargo-like workflow for C++ without generating `CMakeLists.txt`, `Makefile`, or Ninja files. It manages your project configuration in `scrap.toml`, fetches Git dependencies automatically, wires up `-I` include paths, and invokes `g++` or `clang++` directly.

## Installation

What you need as prerequisites:
- A C++ compiler: **`g++`** (GCC) or **`clang++`** (Clang)
- **`git`** (used to fetch library dependencies)

### Install via Cargo

```bash
cargo install --git https://github.com/tanaymetry/scrap.git
```

Verify the installation:

```bash
scrap --version
```

### Install via install.sh (no cargo required)

If you don't have Rust/Cargo installed, use the install script to download a pre-built binary from GitHub Releases:

```bash
curl -fsSL https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh
```

Or download and run it manually:

```bash
wget -qO- https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh
```

The script detects your OS and architecture, downloads the matching binary from the latest release, and installs it to `~/.local/bin` (or `$SCRAP_INSTALL_DIR` if set).

Supported: Linux, macOS, Windows (Git Bash / MSYS2 / WSL) on x86_64 and aarch64.

Update scrap to the latest version from Git:

```bash
scrap -U
# or
scrap --update
```

> [!NOTE]
> Looking to hack on Scrap itself? See [CONTRIBUTING.md](CONTRIBUTING.md) for cloning and local build instructions.

## Quick Start

```bash
scrap new myapp
cd myapp
scrap add fmt
scrap add nlohmann_json
scrap run
```

Edit `src/main.cpp` and `#include` your libraries right away:

```cpp
#include <fmt/core.h>
#include <nlohmann/json.hpp>

int main() {
    nlohmann::json data = {{"tool", "scrap"}, {"fast", true}};
    fmt::print("Hello from {}!\n", data.dump());
    return 0;
}
```

Then run it:

```bash
scrap run
```

## Commands

| Command | Description |
| :--- | :--- |
| `scrap new <name>` | Create a new C++ project (`scrap.toml`, `src/main.cpp`, `.scrap/`) |
| `scrap init [name]` | Initialize Scrap in the current directory (no new folder created) |
| `scrap add <library>...` | Add one or more libraries from the `junkyard` index |
| `scrap add <name> --git <url>` | Add any Git-hosted C++ library (with optional `--tag` and `--include`) |
| `scrap add <name> --local <path>` | Add a library from a local path on the system (with optional `--include`) |
| `scrap remove <library>...` | Remove one or more dependencies from `scrap.toml` and `.scrap/deps/` |
| `scrap build` | Compile all sources in `src/` directly with `g++` or `clang++` |
| `scrap build run` | Build and immediately execute the resulting binary |
| `scrap run` | Execute the previously built binary without rebuilding |
| `scrap list` | List available packages from the junkyard index |
| `scrap list <query>` | Search/filter packages by name |
| `scrap set <key> <value>` | Update any `[package]` or `[settings]` value in `scrap.toml` |
| `scrap get <key>` | Read a configuration value from `scrap.toml` |
| `scrap status` | Show project configuration, compiler settings, and dependencies |
| `scrap clean` | Remove build artifacts in `target-dir` |

### Build caching

Scrap caches the source/build state inside `.scrap/build_cache.toml`. On each `scrap build`, it fingerprints your sources, dependency specs, and build configuration. If nothing changed since the last successful build, Scrap warns you and prompts:

```text
Nothing changed since the last build. Proceed with build? (y/N):
```

Answer `y` to rebuild, or `N` to reuse the cached binary.

Control this behaviour from `scrap.toml` or the CLI:

```toml
[settings]
build-cache = true   # skip rebuild when nothing changed (default: true)
```

```bash
scrap set build-cache false
scrap build --no-cache     # force a rebuild, ignoring the cache
scrap build --yes          # skip the "nothing changed" prompt
```

### `scrap run` vs `scrap build run`

- `scrap run` executes the **previously built** binary only. If no binary exists, it returns a fatal error pointing you to `scrap build`.
- `scrap build run` builds (respecting cache) and immediately executes the resulting binary — the old "build and run" behaviour in one command.

### VS Code / IntelliSense

Scrap generates a `compile_commands.json` in your project root (via `scrap build` and `scrap set`) so that `clangd` and `cpptools` can resolve include paths and compiler flags.

**Scrap never modifies VS Code settings.** Specifically:
- It does **not** write or overwrite `.vscode/settings.json`
- It does **not** touch `c_cpp_properties.json`
- It does **not** modify clangd configuration
- It does **not** change inline suggestions, IntelliSense behavior, or any other editor preference

The only file Scrap writes for tooling is `compile_commands.json` in your project root. All VS Code / editor settings remain entirely under your control.

---

Any header-only or Git-hosted C++ library works out of the box:

```bash
scrap add catch2 --git https://github.com/catchorg/Catch2.git --tag v3.7.1
scrap add mylib --git https://github.com/user/mylib.git --include src
```

#### How `<name>` works with `--git`

When `--git` is provided, the library `<name>` is optional. If omitted, Scrap derives it from the repository URL (e.g. `https://github.com/catchorg/Catch2.git` becomes `catch2`).

You can pass an explicit name when you want a different dependency key:

```bash
scrap add --git https://github.com/user/mylib.git            # name → mylib
scrap add myalias --git https://github.com/user/mylib.git    # name → myalias
```

`LIBRARIES` here is the dependency key under which the Git repo is recorded in `scrap.toml` — it is not an additional repository to clone.

#### Adding libraries from a local path (`--local`)

Use `--local` (or `-l`) to add a C++ library that already exists on your system:

```bash
scrap add mylib --local /home/user/libs/mylib
scrap add --local ./vendor/foo                 # name → foo
scrap add mylib --local /path/to/lib --include src
```

The library `<name>` is optional — if omitted, Scrap derives it from the final path component (e.g. `/home/user/libs/mylib` → `mylib`). The path is stored in `scrap.toml` and used directly for include paths and sources; the library is **not** copied or cloned.

---

### `scrap init`

Initialize Scrap in the **current** directory (no new folder is created):

```bash
scrap init
scrap init myproject
```

This creates:
- `scrap.toml` (if not already present)
- `src/` and `src/main.cpp` (only if missing)
- `.scrap/` directory

Existing files are **never overwritten**.

---
## `scrap.toml` Reference

```toml
[package]
name = "myapp"
version = "0.1.0"
cxx-standard = "c++20"          # c++17 | c++20 | c++23
compiler = "auto"               # auto | gcc | clang | <path>
opt-level = "2"                 # 0 | 1 | 2 | 3 | s | fast | g
warnings = "all"                # none | all | as-errors

[dependencies]
fmt = "11.0.2"
nlohmann_json = "v3.11.3"

[settings]
verbose = false                 # Print exact compiler invocations
parallel = true
target-dir = "target"           # Output directory for compiled binaries
```

Every field in `[package]` and `[settings]` can be changed from the CLI:

```bash
scrap set cxx-standard c++23
scrap set compiler clang
scrap set warnings as-errors
scrap set verbose true
```

## The Junkyard (Library Index)

Scrap resolves named libraries (`scrap add fmt`) from the dedicated **`junkyard`** branch is fetched and cached locally in `~/.scrap/junkyard/`.

Use `--refresh` to re-fetch metadata from the `junkyard` branch.

## Community & Governance

- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md)
- **Security Policy:** [SECURITY.md](SECURITY.md)
- **License:** [MIT](LICENSE)
