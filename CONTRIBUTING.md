# Contributing to Scrap

Thank you for your interest in contributing to **Scrap**!

## Development Setup

You only need to clone the repository if you are contributing to Scrap itself.

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (edition 2024 / Rust 1.85+)
- `git`
- `g++` or `clang++` (for end-to-end C++ build tests)

### Building & Testing Locally

```bash
git clone https://github.com/tanaymetry/scrap.git
cd scrap
cargo build
cargo test
```

Run the CLI directly during development:

```bash
cargo run -- --help
```

## Design Principles

1. **No CMake / Ninja / Makefiles:** Scrap invokes `g++` or `clang++` directly.
2. **Clarity and UX first:** Keep error messages clear, actionable, and concise.
3. **Idiomatic Rust:** Run `cargo fmt` and `cargo clippy` before opening a pull request.
4. **Tests required:** Add unit tests for new config keys, registry entries, or command logic.

## Pull Request Process

1. Fork the repository and create a branch from `main` (`feat/my-feature` or `fix/my-bug`).
2. Make focused, minimal changes with tests.
3. Verify `cargo test` passes with zero warnings.
4. Open a pull request using the provided PR template.
