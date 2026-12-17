# Lesson 38 — Rust Code Quality and Tooling

Standardizes formatting (`rustfmt`), linting (`clippy`), documentation (`rustdoc`), dependency auditing (`cargo audit`, `cargo deny`, `cargo tree`), and feature/platform matrix checks.

## Essential Workspace Quality Pipeline

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
cargo check --no-default-features -p cargo_and_project_management
cargo check --all-features -p cargo_and_project_management
```

## Tooling Roles

| Tool | Purpose |
|---|---|
| `rustfmt` | Zero-debate deterministic code formatting (`cargo fmt`) |
| `clippy` | 700+ idiomatic, correctness, and performance lints (`#![warn(clippy::all)]`) |
| `rustdoc` | Generates browsable HTML docs + validates intra-doc links (`#![warn(rustdoc::broken_intra_doc_links)]`) |
| `cargo-audit` | Checks `Cargo.lock` against the RustSec vulnerability database |
| `cargo-deny` | Enforces allowed open-source licenses, bans crates, and flags duplicates |
| `cargo-tree` | Visualizes dependency graphs (`cargo tree -d` shows duplicate versions) |

## Exercises

1. Run `cargo clippy -p code_quality_and_tooling --all-targets -- -D warnings`.
2. Run `cargo doc -p code_quality_and_tooling --no-deps` and inspect the generated HTML docs.

## Official Documentation

- [The Clippy Book](https://doc.rust-lang.org/clippy/)
- [The Rustdoc Book](https://doc.rust-lang.org/rustdoc/)
- [cargo-deny Book](https://embarkstudios.github.io/cargo-deny/)
