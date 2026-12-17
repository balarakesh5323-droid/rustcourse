# Lesson 26 — Cargo and Project Management

Multi-crate workspaces, `Cargo.toml` vs `Cargo.lock`, semantic versioning, optional Cargo features, dev/release build profiles, and `cfg(...)` conditional compilation. *(Builds on single-crate `mod` / `pub use` covered in Lesson 11.)*

## Concepts Covered

| Concept | Syntax / File | Notes |
|---|---|---|
| Cargo workspace | `[workspace] members = [...]` | Shares one `Cargo.lock` and `target/` directory |
| Local path crates | `dep = { path = "../26_cargo_workspace_core" }` | Consume workspace library crates without publishing |
| `Cargo.toml` vs `Cargo.lock` | Manifest vs resolved lockfile | Commit `Cargo.lock` for binaries/workspaces; libraries omit it when standalone |
| SemVer & pinning | `"1.2"`, `"~1.2.3"`, `"=1.2.3"` | Caret (`1.2` = `^1.2`) is default; `~` pins minor; `=` pins exact |
| Features & optional deps | `[features]`, `optional = true`, `dep:pkg` | Additive feature flags; keep features additive (never mutually exclusive) |
| Build profiles | `[profile.dev]`, `[profile.release]` | `opt-level`, `lto`, `codegen-units`, `debug-assertions` |
| Conditional compilation | `#[cfg(...)]`, `cfg!(...)` | Compile-time OS, arch, test, or feature checks |

## Good Practices vs Bad Practices

- **Good:** Commit `Cargo.lock` for applications and workspaces so CI and production builds are reproducible; keep feature flags additive so enabling `--all-features` never breaks compilation.
- **Bad:** Using mutually exclusive features (`--features json` breaking if `--features yaml` is also enabled), or duplicating dependencies across crates instead of `[workspace.dependencies]`.

## Common Mistakes & Compiler Errors

- **Cyclic crate dependencies:** Crate A depending on B while B depends on A is rejected by Cargo (`cyclic package dependency`). Extract shared domain types into a lower crate (`core`).
- **Non-additive `#[cfg(feature = ...)]`:** Writing `#[cfg(not(feature = "..."))]` that changes return types breaks `--all-features`. Keep public signatures identical regardless of features.

## Ownership, Performance & Security Considerations

- **Performance:** Release builds (`--release`) enable LLVM optimizations (`opt-level = 3`), turning zero-cost abstractions and iterators into tight machine code; `lto = "thin"` improves cross-crate inlining.
- **Security:** `Cargo.lock` pins exact transitive hashes; audit transitive crates regularly (`cargo audit`, covered in Lesson 38) and publish crates with `cargo publish --dry-run` before releasing.

## Exercises

1. Run `cargo run -p cargo_and_project_management --features pretty-banner` and inspect how `cargo_workspace_core/strict-slugs` is enabled transitively.
2. Run `cargo run -p cargo_and_project_management --no-default-features` and compare output.
3. Run `cargo test --workspace -p cargo_and_project_management -p cargo_workspace_core`.
4. Add a `[workspace.dependencies]` entry in a scratch workspace and inherit it via `dep.workspace = true`.

## Official Documentation

- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [The Cargo Book — Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Cargo Book — Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
