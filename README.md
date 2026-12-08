<div align="center">

# scrap

**A simple, fast, scrappy C++ package manager.**

[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![C++17 / 20 / 23](https://img.shields.io/badge/C%2B%2B-17%20%7C%2020%20%7C%2023-00599C?style=flat-square&logo=cplusplus)](https://isocpp.org/)
[![License: MIT](https://img.shields.io/github/license/tanaymetry/scrap?style=flat-square)](LICENSE)
[![GitHub Issues](https://img.shields.io/github/issues/tanaymetry/scrap?style=flat-square)](https://github.com/tanaymetry/scrap/issues)
[![Status: Active](https://img.shields.io/badge/status-active%20v0.1.0-brightgreen?style=flat-square)](#)

</div>

---

## Why Scrap?

C++ is fast. Setting up a C++ project shouldn't take half an afternoon.

Scrap gives you a Cargo-like workflow for C++ without generating `CMakeLists.txt`, `Makefile`, or Ninja files. It manages your project configuration in `scrap.toml`, fetches Git dependencies automatically, wires up `-I` include paths, and invokes `g++` or `clang++` directly.

---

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

> [!NOTE]
> Looking to hack on Scrap itself? See [CONTRIBUTING.md](CONTRIBUTING.md) for cloning and local build instructions.

---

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

---

## Commands

| Command | Description |
| :--- | :--- |
| `scrap new <name>` | Create a new C++ project (`scrap.toml`, `src/main.cpp`, `.scrap/`) |
| `scrap add <library>...` | Add one or more libraries from the `junkyard` index |
| `scrap add <name> --git <url>` | Add any Git-hosted C++ library (with optional `--tag` and `--include`) |
| `scrap remove <library>...` | Remove one or more dependencies from `scrap.toml` and `.scrap/deps/` |
| `scrap build` | Compile all sources in `src/` directly with `g++` or `clang++` |
| `scrap run` | Build and run the project binary |
| `scrap set <key> <value>` | Update any `[package]` or `[settings]` value in `scrap.toml` |
| `scrap get <key>` | Read a configuration value from `scrap.toml` |
| `scrap status` | Show project configuration, compiler settings, and dependencies |
| `scrap clean` | Remove build artifacts in `target-dir` |

### Adding Custom Git Libraries

Any header-only or Git-hosted C++ library works out of the box:

```bash
scrap add catch2 --git https://github.com/catchorg/Catch2.git --tag v3.7.1
scrap add mylib --git https://github.com/user/mylib.git --include src
```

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

---

## The Junkyard (Library Index)

Scrap resolves named libraries (`scrap add fmt`) from the dedicated **`junkyard`** branch using a **Cargo-style sharded sparse index**—only the single `.toml` file for the requested library is fetched and cached locally in `~/.scrap/junkyard/`, so lookup stays `O(1)` regardless of how large the index grows.

- `1/<name>.toml` (1-char names)
- `2/<name>.toml` (2-char names)
- `3/<c1>/<name>.toml` (3-char names, e.g. `3/f/fmt.toml`)
- `<c1c2>/<c3c4>/<name>.toml` (4+ char names, e.g. `nl/oh/nlohmann_json.toml`)

Use `--refresh` to re-fetch metadata from the `junkyard` branch, or set `SCRAP_JUNKYARD_URL` to point to a custom index mirror.

---

## Community & Governance

- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md)
- **Security Policy:** [SECURITY.md](SECURITY.md)
- **License:** [MIT](LICENSE)
