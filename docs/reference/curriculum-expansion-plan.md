# Rust Course Expansion & Deduplication Plan (Lessons 26–57)

**Decisions Confirmed:**
- **Deduplication Strategy:** Expand existing Lessons 01–25 where subtopics are incomplete; create new Cargo crates (`lessons/26_*` onward) for genuinely new topics.
- **Batching:** Implement in themed batches starting with **Part A (Lessons 26–35)**, followed by Part B (36–40), Part C (41–43), Part D (44–47), Part E (48–49), Part F (50–52), and Part G (53–57).
- **Part H (Lessons 58–60):** Deferred until Parts A–G are complete.

---

## Deduplication Map: Lessons 01–25 vs New Lessons 26–57

| Existing Lesson | What It Already Covers | Expansion Applied / Planned | Related New Lesson (No Duplication) |
|---|---|---|---|
| `01_variables_and_mutability` | `let`, `let mut`, shadowing, `const` | Fix `const` expression demo, clarify `spaces` shadow output, add unit tests | — |
| `02_data_types` | Scalars, `wrapping_add`, basic `String`/`&str`, tuples, arrays | Fix README "What's next" & float literal exercise | `27_strings_and_slices` (heap layout, UTF-8, `Cow`, `write!`, `String` util lib) |
| `04_control_flow` / `07_enums_and_pattern_matching` | `match`, guards, `if let`, `while let`, `@` ranges | Cross-link to Lesson 28; note early-return in `Order` flow | `28_advanced_pattern_matching` (`let...else`, `matches!`, refutable/irrefutable, slice patterns, command parser) |
| `09_collections` | `Vec`, `String`, `HashMap`, `entry()` | Add `.collect()` into `HashMap` demo & unit tests | `27_strings_and_slices` |
| `10_traits_and_generics` | Basic traits, bounds, `where`, `Display`, `Box<dyn Shape>` | Add default-method override demo & safe `largest` returning `Option<&T>` | `29_advanced_traits` (associated types, supertraits, blanket impls, orphan rules, `TryFrom`, `ToOwned`, HRTBs) |
| `11_modules_and_crates` | `mod`, `pub`, `pub use`, single-crate lib+bin, unit tests | Cross-link to Lesson 26 workspace/features | `26_cargo_and_project_management` (multi-crate workspace, features, profiles, `cfg`, `Cargo.lock`) |
| `13_lifetimes` | `'a` basics, elision rules 1–3, `'static`, `Excerpt<'a>` | Cross-link to Lesson 31 | `31_advanced_lifetimes` (variance/`'a: 'b`, multi-lifetime structs, `T: 'a`, `for<'a>`, async lifetimes, parser) |
| `14_smart_pointers` | `Box`, `List`, `Deref`, `Drop`, `Rc`, `RefCell` | Cross-link to Lesson 30 | `30_advanced_memory_management` (drop order, `Cow`, `Cell`, `DerefMut`, `Mutex`/`RwLock`, `Weak` cycles, cache) |
| `15_async_and_concurrency` | `spawn`, `scope`, `mpsc`, `Arc<Mutex>`, `Future::poll` | Join `capstone` worker handles + cross-link 32/41 | `32_advanced_concurrency` (`Send`/`Sync`, atomics/ordering, `RwLock`, custom `ThreadPool`) & Part C (41–43) |
| `16`–`25` (Backend) | Axum, Serde, SQLx, S3, Redis, JWT, OpenAPI, RBAC, Multi-tenancy | Address security/error audit items in Parts B, D, E, F | Parts B, D, E, F, G (Testing, `thiserror`/`anyhow`, HTTP/Resilience, DB patterns, Security, Tracing/Docker/CI) |

---

## Batch Roadmap

- [x] **Batch 1 — Part A (Lessons 26–35) + 01–15 Expansions**
  - [x] `26_cargo_and_project_management` (+ helper workspace crate `26_cargo_workspace_core`)
  - [x] `27_strings_and_slices`
  - [x] `28_advanced_pattern_matching`
  - [x] `29_advanced_traits`
  - [x] `30_advanced_memory_management`
  - [x] `31_advanced_lifetimes`
  - [x] `32_advanced_concurrency`
  - [x] `33_macros` (+ proc-macro crate `33_macros_derive`)
  - [x] `34_unsafe_rust`
  - [x] `35_std_deep_dive`
  - [x] Expand Lessons 01, 02, 09, 10, 15 where incomplete
  - [x] Update RustVault `reference-content/` & `reference-app/`
- [x] **Batch 2 — Part B (Lessons 36–40): Testing, Quality, Error Architecture, Benchmarking**
  - [x] `11_modules_and_crates/tests/store_integration.rs`
  - [x] `36_testing_fundamentals`
  - [x] `37_advanced_testing`
  - [x] `38_code_quality_and_tooling`
  - [x] `39_error_handling_architecture`
  - [x] `40_performance_and_benchmarking`
  - [x] Update RustVault topics, project guides, and index
- [ ] **Batch 3 — Part C (Lessons 41–43): Tokio, Advanced Async, Streams & Parallelism**
- [ ] **Batch 4 — Part D (Lessons 44–47): Axum Architecture, HTTP, Validation, Resilience**
- [ ] **Batch 5 — Part E & F (Lessons 48–52): PostgreSQL/DB Patterns & Security/Auth**
- [ ] **Batch 6 — Part G (Lessons 53–57): Observability, Config, Docker, CI/CD, Reliability**
