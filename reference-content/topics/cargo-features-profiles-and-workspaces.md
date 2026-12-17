---
id: cargo-features-profiles-and-workspaces
title: Cargo Workspaces, Features, SemVer & Build Profiles
shortDescription: "`Cargo.toml` vs `Cargo.lock`, workspace path dependencies, additive Cargo `[features]`, `dev`/`release` profiles, and `cfg!` conditional compilation."
category: advanced-rust
difficulty: intermediate
tags:
  - cargo
  - workspace
  - features
  - semver
  - profiles
  - cfg
aliases:
  - Cargo.lock vs Cargo.toml
  - Cargo features
  - build profiles
prerequisites:
  - modules-crates-and-workspaces
related:
  - traits-and-generics
  - macros-declarative-and-procedural
projects:
  - 26_cargo_workspace_core
  - 26_cargo_and_project_management
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Cargo Book - Workspaces
    url: https://doc.rust-lang.org/cargo/reference/workspaces.html
  - title: The Cargo Book - Features
    url: https://doc.rust-lang.org/cargo/reference/features.html
---

## 1. What Is It?

**Quick Explanation:** Cargo manages builds, dependency resolution (`Cargo.toml` → `Cargo.lock`), feature flags (`[features]`), compilation profiles (`dev` vs `release`), and multi-crate workspaces (`[workspace]`).

**Deep Dive:** Splitting a project into workspace crates (`cargo_workspace_core` + `cargo_and_project_management`) isolates pure domain logic from CLI/HTTP layers and lets Cargo cache unchanged crates independently. Feature flags must remain additive so enabling `--all-features` across a workspace never triggers conflicting implementations.

## 2. Why Does Rust Provide It?

Deterministic dependency locking (`Cargo.lock`), standardized semantic versioning, and built-in conditional compilation (`#[cfg(...)]`) replace ad-hoc Makefiles and fragile global dependency caches.

## 3. When Should I Use It?

- **Multi-crate workspaces:** Any backend separating domain, storage, and transport crates, or hosting companion proc-macro crates (`33_macros_derive`).
- **Features:** Opt-in capabilities (`axum/macros`, `axum/multipart`, `cargo_workspace_core/strict-slugs`).

## 4. When Should I Avoid It?

- Avoid mutually exclusive feature flags (e.g. `#[cfg(all(feature = "a", feature = "b"))] compile_error!(...)`) when additive traits or runtime config work cleanly.

## 5. Basic Syntax

```toml
[features]
default = ["compact-output"]
compact-output = []
pretty-banner = ["cargo_workspace_core/strict-slugs"]

[dependencies]
cargo_workspace_core = { path = "../26_cargo_workspace_core" }
```

## 6. Detailed Syntax

- **SemVer ranges:** `"1.2"` means `>=1.2.0, <2.0.0`; `"~1.2.3"` pins minor `>=1.2.3, <1.3.0`; `"=1.2.3"` pins exact.
- **Conditional compilation:** `#[cfg(target_os = "windows")]` omits items at compile time; `cfg!(debug_assertions)` evaluates to a compile-time `bool`.

## 7. Practical Examples

### [Repository Excerpt] Workspace Crate & Feature-Gated Helper (`lessons/26_cargo_and_project_management/src/lib.rs#L3-L39`)

```rust
pub fn build_mode() -> &'static str {
    if cfg!(debug_assertions) {
        "dev-debug"
    } else {
        "release-optimized"
    }
}

pub fn format_package_slug(title: &str) -> String {
    let slug = cargo_workspace_core::slugify(title);
    #[cfg(feature = "compact-output")]
    {
        format!("[compact] {slug}")
    }
    #[cfg(not(feature = "compact-output"))]
    {
        format!("slug={slug}")
    }
}
```

## 8. Line-by-Line Explanation

1. `cfg!(debug_assertions)` — Evaluates to `true` in `dev`/`test` builds and `false` under `--release`.
2. `cargo_workspace_core::slugify(title)` — Calls the sibling workspace crate linked via `{ path = "../26_cargo_workspace_core" }`.

## 9. Common Mistakes

- **Changing public signatures behind `#[cfg(feature = "...")]`:** Causes compilation failures when another workspace crate enables extra features.
- **Ignoring `Cargo.lock` for binaries:** Always commit `Cargo.lock` in binary/application repositories so CI builds match production.

## 10. Compiler Errors and Solutions

- **`cyclic package dependency`**: Extract shared types into a lower-level `core` crate so dependencies form a DAG.

## 11. Best Practices

- Use `[workspace.dependencies]` in large workspaces to keep crate versions synchronized.
- Run `cargo test --all-features` and `cargo check --no-default-features` in CI.

## 12. Performance Considerations

- `[profile.release]` with `lto = "thin"` improves cross-crate inlining; keep `dev` builds fast with `opt-level = 0` (or `opt-level = 1` for dependencies).

## 13. Security Considerations

- Verify dependency provenance and advisories with `Cargo.lock` + `cargo audit` / `cargo deny`.

## 14. Production-Quality Usage

- **Beginner-friendly:** Single crate with default dependencies.
- **Idiomatic:** Workspace splitting `core` library and thin binary with additive features.
- **Production-ready:** `[workspace.dependencies]`, `Cargo.lock` committed, CI matrix checking `--no-default-features` and `--all-features`, plus `cargo publish --dry-run`.

## 15. Related Topics

- [Modules, Crates & Workspaces](/topics/modules-crates-and-workspaces)
- [Macros: Declarative & Procedural](/topics/macros-declarative-and-procedural)

## 16. Official Rust Documentation

- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [The Cargo Book — Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
