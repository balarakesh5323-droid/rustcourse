---
id: code-quality-clippy-and-rustdoc
title: Code Quality — Clippy, rustfmt, rustdoc, cargo audit & cargo deny
shortDescription: "Automated Rust quality gates: `cargo fmt`, `cargo clippy -D warnings`, `rustdoc`, `cargo audit`, `cargo deny`, and feature matrix checks."
category: advanced-rust
difficulty: intermediate
tags:
  - clippy
  - rustfmt
  - rustdoc
  - cargo-audit
  - cargo-deny
  - quality
aliases:
  - Clippy lints
  - quality pipeline
  - cargo audit
prerequisites:
  - cargo-features-profiles-and-workspaces
  - testing-fundamentals-and-fixtures
related:
  - error-handling-architecture-thiserror
projects:
  - 38_code_quality_and_tooling
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Clippy Book
    url: https://doc.rust-lang.org/clippy/
  - title: The Rustdoc Book
    url: https://doc.rust-lang.org/rustdoc/
---

## 1. What Is It?

**Quick Explanation:** Rust ships an integrated quality toolchain: `rustfmt` enforces consistent formatting, `clippy` catches subtle bugs and non-idiomatic patterns, `rustdoc` builds documentation and checks doc links, and `cargo audit` / `cargo deny` scan `Cargo.lock` for CVEs, license violations, and duplicate crates.

**Deep Dive:** Enabling crate-level attributes (`#![warn(clippy::all, rustdoc::broken_intra_doc_links)]`) and running `cargo clippy --workspace --all-targets -- -D warnings` in CI turns warnings into hard gates across binaries, libraries, examples, and tests.

## 2. Why Does Rust Provide It?

Standardized formatting and compiler-integrated linting remove bikeshedding during code review and catch real performance/correctness defects (`ptr_arg`, `needless_question_mark`, `await_holding_lock`) early.

## 3. When Should I Use It?

- Every commit/PR in any Cargo workspace (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo doc --no-deps`).

## 4. When Should I Avoid It?

- Avoid globally enabling `clippy::pedantic` as deny-all without reviewing overrides, and never slap `#[allow(clippy::all)]` over entire modules—keep `#[allow(...)]` narrow with a reason comment.

## 5. Basic Syntax

```rust
#![warn(clippy::all, rustdoc::broken_intra_doc_links)]
```

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
```

## 6. Detailed Syntax

- **Dependency hygiene:** `cargo tree -d` reveals duplicate crate versions; `cargo audit` checks RustSec advisories; `cargo deny check` enforces licenses and bans.

## 7. Practical Examples

### [Repository Excerpt] Canonical Workspace Quality Pipeline (`lessons/38_code_quality_and_tooling/src/lib.rs#L14-L38`)

```rust
pub fn workspace_quality_pipeline() -> Vec<QualityCheck> {
    vec![
        QualityCheck { name: "Formatting", program: "cargo", args: &["fmt", "--all", "--", "--check"] },
        QualityCheck { name: "Clippy Lints", program: "cargo", args: &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"] },
        QualityCheck { name: "Unit & Integration Tests", program: "cargo", args: &["test", "--workspace"] },
        QualityCheck { name: "Documentation Build", program: "cargo", args: &["doc", "--workspace", "--no-deps"] },
    ]
}
```

## 8. Line-by-Line Explanation

1. `--all-targets` — Ensures Clippy inspects `src/lib.rs`, `src/main.rs`, `src/bin/*`, `tests/*`, and benchmarks alike.
2. `-- -D warnings` — Fails CI on any compiler or Clippy warning.

## 9. Common Mistakes

- **Checking only default features:** Always check `--no-default-features` and `--all-features` so conditional compilation bugs don't slip through.

## 10. Compiler Errors and Solutions

- **`clippy::await_holding_lock`**: Drop `std::sync::MutexGuard` before `.await`.

## 11. Best Practices

- Run `cargo fmt --all` on save and enforce `--check` + `clippy -D warnings` in GitHub Actions.

## 12. Performance Considerations

- Clippy flags unnecessary `.clone()`, `&Vec<T>`/`&String` (`ptr_arg`), and redundant allocations automatically.

## 13. Security Considerations

- `cargo audit` and `cargo deny` detect known CVEs in `Cargo.lock` before deployment.

## 14. Production-Quality Usage

- **Beginner-friendly:** Occasional `cargo check`.
- **Idiomatic:** `cargo fmt` + `cargo clippy --all-targets`.
- **Production-ready:** Automated CI gate running `fmt --check`, `clippy -D warnings`, `test`, `doc --no-deps`, feature matrix checks, and `cargo audit`/`cargo deny`.

## 15. Related Topics

- [Cargo Workspaces, Features & Build Profiles](/topics/cargo-features-profiles-and-workspaces)
- [Rust Testing Fundamentals & Fixtures](/topics/testing-fundamentals-and-fixtures)

## 16. Official Rust Documentation

- [The Clippy Book](https://doc.rust-lang.org/clippy/)
- [The Rustdoc Book](https://doc.rust-lang.org/rustdoc/)
