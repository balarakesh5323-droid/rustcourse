# Lesson 11 — Modules, Crates, and Project Organization

This lesson breaks the single-file pattern: the lesson **is** a multi-file
crate. A small task tracker, split into layers the way real projects are.

## Project layout

```
lessons/11_modules_and_crates/
├── Cargo.toml
└── src/
    ├── main.rs           <- default binary: thin wiring
    ├── lib.rs            <- crate root: mod declarations + re-exports
    ├── domain.rs         <- types: Task, Priority (imports NOTHING)
    ├── store.rs          <- logic: TaskStore (+ unit tests)
    ├── report.rs         <- presentation: formatting functions
    └── bin/
        └── summarize.rs  <- second binary: --bin summarize
```

## Concepts covered

| Concept | Key idea |
|---|---|
| Module | A scope inside a crate — namespace + privacy boundary. `mod domain;` pulls `src/domain.rs` into the crate. |
| File modules | `mod name;` looks for `name.rs` (or `name/mod.rs`) next to the declaring file. Rust never globs directories — you declare the tree. |
| `pub` | **Private by default.** `pub struct`/`pub fn` escape the module; fields stay private unless marked. |
| Re-exports | `pub use crate::domain::Task;` in lib.rs — curated names at the crate root; callers never need to know your file layout. |
| Paths | `crate::` = from the crate root; `super::` = parent module; plain names = current scope. |
| lib + bin package | `src/lib.rs` = reusable, testable library; `src/main.rs` + `src/bin/*.rs` = thin entry points. The canonical project shape. |
| Multiple binaries | Every `src/bin/*.rs` becomes a `cargo run --bin <name>` target sharing one library. |
| Unit tests | `#[cfg(test)] mod tests` lives WITH the code it tests; `cargo test` finds them automatically. |
| Architecture | Dependency rule: imports point **inward** — domain ← store ← report ← entry point. Inner layers know nothing about outer ones. |
| Build patterns | debug vs `--release` profiles; workspaces (this whole tutorial!); `cargo test`; one library, many entry points. |

## Real-world notes

- `name.rs` vs `name/mod.rs` — both work; pick one style and stay consistent.
- Re-export at the crate root (`pub use`) so internal reshuffling never breaks callers — the "front desk" pattern.
- The dependency rule (imports point inward) is what makes code *replaceable*: swap the storage, swap the front end, keep the domain.
- Entry points stay thin: parsing, wiring, I/O. Logic lives in the lib, where tests can reach it.
- This tutorial repo itself is a Cargo **workspace** — every lesson is a member package, one build graph.

## Run it

From the repository root:

```bash
cargo run -p modules_and_crates
cargo run -p modules_and_crates --bin summarize
cargo test -p modules_and_crates
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Probe the walls.** In `boundaries_and_privacy()` uncomment the privacy
   probes ONE AT A TIME (plus the commented `use` at the top of main.rs)
   and read each error: private field `title`, private field `tasks`,
   private module `domain`. Comment each back after reading.
2. **A new module.** Create `src/stats.rs` with
   `pub fn completion_rate(store: &TaskStore) -> f64` (done ÷ total;
   guard the empty store). Declare it in lib.rs (`mod stats;` plus
   re-export or `pub mod stats;`) and call it from `the_app()`. Forget
   `pub` anywhere and the compiler tells you exactly where.
3. **Expose iteration, add a third binary.** `TaskStore` has no way to
   loop over all tasks. Add `pub fn all(&self) -> &[Task]` (a slice —
   clean, no internals leak), then write `src/bin/list.rs` that prints
   every task with `report::task_line`. Run it with
   `cargo run -p modules_and_crates --bin list`.
4. **Swap the storage.** The architecture promised: change internals
   without touching callers. Replace `tasks: Vec<Task>` in store.rs with
   `tasks: VecDeque<Task>` (`use std::collections::VecDeque;`,
   `push_back` instead of `push` — `get`/`get_mut`/`iter`/`len` all still
   work). Build: main.rs, report.rs, lib.rs — not one line changes.
   That's layering paying off.
5. **Tests.** Add a third test to store.rs: a fresh store `is_empty()`,
   add one task → `len() == 1`, `is_empty()` false. Run
   `cargo test -p modules_and_crates`.
6. **Release profile.** Run `cargo build -p modules_and_crates --release`
   and look in `target/release/`: the library artifact plus TWO
   executables. Compare with `target/debug/`.

## What's next

Lesson 12: iterators and closures — the `Iterator` trait up close and closure capture rules. Lifetimes (promised in Lesson 08) follow in Lesson 13.