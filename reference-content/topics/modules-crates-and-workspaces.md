---
id: modules-crates-and-workspaces
title: Modules, Crates, Privacy & Cargo Workspaces
shortDescription: File modules (`mod`), default privacy, curated `pub use` re-exports, lib + multi-bin targets, `#[cfg(test)]`, and workspaces.
category: advanced-rust
difficulty: intermediate
tags:
  - modules
  - crates
  - workspaces
  - pub-use
  - privacy
  - cargo
aliases:
  - Cargo workspaces
  - lib.rs vs main.rs
  - unit tests
prerequisites:
  - structs-and-methods
related:
  - traits-and-generics
  - axum-servers-routing-and-handlers
projects:
  - 11_modules_and_crates
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Packages, Crates, and Modules
    url: https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html
  - title: The Cargo Book - Workspaces
    url: https://doc.rust-lang.org/cargo/reference/workspaces.html
---

## 1. What Is It?

**Quick Explanation:** Rust organizes code into **packages** (`Cargo.toml`), **crates** (library `src/lib.rs` and binaries `src/main.rs` or `src/bin/*.rs`), and **modules** (`mod foo;` private by default, `pub` to expose). **Workspaces** share one `Cargo.lock` and `target/` across multiple crates.

**Deep Dive:** Keep domain types and business logic inside `src/lib.rs` with internal private modules (`mod domain; mod store;`) and expose a flat curated API using `pub use`. Binaries (`src/main.rs`, `src/bin/summarize.rs`) stay thin, importing the library crate by package name (`use modules_and_crates::{Priority, Task, TaskStore};`).

## 2. Why Does Rust Provide It?

Default privacy forces clean module boundaries: struct fields stay private so constructors/methods protect invariants, and internal refactors don't break external consumers.

## 3. When Should I Use It?

- **Library + binary split:** Every non-trivial CLI or Axum service (makes domain logic unit-testable and reusable across multiple binaries or integration tests).
- **`pub use` re-exports:** Exposing public types at the crate root without leaking deep internal folder paths.
- **Cargo workspaces:** Multi-crate backends (`api`, `domain`, `infra`) or lesson repositories sharing `Cargo.lock` and `target/`.

## 4. When Should I Avoid It?

- Avoid declaring the same `mod foo;` in both `src/lib.rs` and `src/main.rs` (that compiles `foo` twice into distinct incompatible types!).

## 5. Basic Syntax

```rust
// src/lib.rs
mod domain;
pub mod report;
mod store;

pub use crate::domain::{Priority, Task};
pub use crate::store::TaskStore;
```

## 6. Detailed Syntax

- **Paths:** `crate::...` starts at crate root; `super::...` goes to parent module (`use super::*;` in `#[cfg(test)] mod tests`).
- **Multiple binaries:** Any file in `src/bin/<name>.rs` compiles as an extra binary (`cargo run -p pkg --bin <name>`).
- **Scoped visibility:** `pub(crate)` exposes items across the crate without making them part of the public external API.

## 7. Practical Examples

### [Repository Excerpt] Curated Crate Root & Unit Tests (`lessons/11_modules_and_crates/src/lib.rs#L28-L34`, `src/store.rs#L73-L97`)

```rust
// src/lib.rs
mod domain;
pub mod report;
mod store;

pub use crate::domain::{Priority, Task};
pub use crate::store::TaskStore;

// src/store.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completing_validates_index() {
        let mut store = TaskStore::new();
        store.add(Task::new("only one", Priority::Medium));
        assert!(store.complete(0));
        assert!(!store.complete(99));
    }
}
```

## 8. Line-by-Line Explanation

1. `mod domain; mod store;` — Loads `src/domain.rs` and `src/store.rs` privately into the library crate.
2. `pub use crate::domain::{Priority, Task};` — Re-exports those types at crate root so consumers write `use modules_and_crates::Task;`.
3. `#[cfg(test)] mod tests { use super::*; ... }` — Compiles tests only during `cargo test`, accessing private helpers if needed while testing public behavior.

## 9. Common Mistakes

- **Duplicate `mod` declarations:** Putting `mod domain;` in `main.rs` when `lib.rs` already owns it creates two separate `Task` types.
- **Unnecessary multi-pass reporting (`11_modules_and_crates/src/report.rs:20-27`):** `report::by_priority` scans `store` 3 times instead of summarizing in one pass.

## 10. Compiler Errors and Solutions

- **`E0603: struct field is private`**: Expose a read-only getter method (`pub fn title(&self) -> &str`) or constructor (`pub fn new(...)`).
- **`E0433: failed to resolve: use of undeclared crate or module`**: Add `mod name;` in `lib.rs`/`main.rs`, or import via `crate::` / package name.

## 11. Best Practices

- Maintain inward-facing dependencies (`domain` ← `store` ← `report` ← `main.rs` / `bin/`).
- Put `#[cfg(test)] mod tests` right inside the modules they verify.
- Use `pub(crate)` for internal helper modules that shouldn't leak to downstream crates.

## 12. Performance Considerations

- Sharing a Cargo workspace cuts disk and compile times dramatically across crates with overlapping dependencies (`axum`, `tokio`, `serde`).

## 13. Security Considerations

- Encapsulating validated constructors (`Task::new`, `TenantId::parse`) behind private fields guarantees untrusted states cannot be constructed directly with struct literals.

## 14. Production-Quality Usage

- **Beginner-friendly:** Everything inside one `src/main.rs`.
- **Idiomatic:** Thin `src/main.rs` delegating to `src/lib.rs` with private submodules and `pub use` root exports.
- **Production-ready:** Cargo workspace splitting domain, storage/SQLx, and HTTP transport crates with unit + `oneshot` integration tests.

## 15. Related Topics

- [Structs & Methods](/topics/structs-and-methods)
- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)

## 16. Official Rust Documentation

- [The Rust Book — Managing Growing Projects](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
