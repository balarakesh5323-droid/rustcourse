# Repository Audit: `rustcourse` (`RustDemo`)

**Repository URL:** `https://github.com/balarakesh5323-droid/rustcourse`  
**Local Workspace Root:** `c:\Users\balar\RustroverProjects\RustDemo`  
**Cargo Workspace Resolver:** `3`  
**Rust Edition (all 25 crates):** `2024`  
**Toolchain Verified:** `cargo 1.100.1`  
**Audit Date:** 2026-12-17  

---

## 1. Executive Summary

The `rustcourse` workspace is a structured 25-lesson Rust curriculum progressing from core language fundamentals (Lessons 01–10), crate/module architecture and intermediate-to-advanced language mechanics (Lessons 11–15), through production-oriented backend web development with Axum, Serde, SQLx/PostgreSQL, S3-compatible object storage, Redis rate limiting, JWT + Argon2id authentication, OpenAPI/Swagger, RBAC, and pooled multi-tenancy (Lessons 16–25).

Key workspace characteristics discovered by reading every `Cargo.toml`, `README.md`, `src/*.rs`, and SQL migration:

1. **Zero external dependencies in Lessons 01–15:** All 15 language-foundation crates rely exclusively on the Rust standard library (`std`).
2. **Multi-file library + binary split in Lesson 11 only:** `11_modules_and_crates` is the only crate with `src/lib.rs`, domain/store/report submodules (`src/domain.rs`, `src/store.rs`, `src/report.rs`), a secondary binary (`src/bin/summarize.rs`), and standard `#[cfg(test)] mod tests` unit tests.
3. **Dual-mode backend crates (Lessons 16, 18–25):** Backend lessons execute a deterministic guided tour + in-process `tower::ServiceExt::oneshot` verification suite when invoked with `cargo run -p <package>`, and bind an HTTP server (`127.0.0.1:3001`–`3008`, or `3000` in Lesson 16) when passed `--serve`.
4. **Database & external service dependencies:**
   - Lesson 19 (`axum_postgres_and_crud`): PostgreSQL via `sqlx` `0.9` with embedded migration `lessons/19_axum_postgres_and_crud/migrations/20260101000000_create_posts.sql`.
   - Lesson 20 (`s3_object_storage`): S3-compatible object store (e.g., RustFS/MinIO) via `aws-sdk-s3` `1` (`force_path_style(true)`).
   - Lesson 21 (`rate_limiting_redis`): Redis via `redis` `1` (`ConnectionManager` + Lua `EVALSHA` sliding window).
   - Lesson 22 (`jwt_auth`): PostgreSQL (`sqlx` `0.9`), Redis (`redis` `1`), `jsonwebtoken` `12` (`rust_crypto`), `argon2` `0.5`, `sha2` `0.10`.
   - Lesson 23 (`openapi_swagger`): `utoipa` `6` + `utoipa-swagger-ui` `10` (`axum`, `vendored`).
   - Lessons 24–25 (`rbac`, `multi_tenancy`): In-memory `Arc<Mutex<Store>>` + `argon2` `0.5` password hashing.
5. **Testing pattern:** Only Lesson 11 contains `#[test]` unit tests (`src/store.rs`); Lessons 16–25 verify behavior via runtime `oneshot` calls and `assert!`/`assert_eq!` inside `main()` tour functions.

---

## 2. Workspace Inventory (All 25 Members)

| # | Directory | Package Name | Edition | External Crates | Files | Primary Concepts |
|---|-----------|--------------|---------|-----------------|-------|------------------|
| 01 | `lessons/01_variables_and_mutability` | `variables_and_mutability` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (137 L) | `let`, `let mut`, shadowing, `const`, inference |
| 02 | `lessons/02_data_types` | `data_types` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (258 L) | Scalars, `wrapping_add`, UTF-8 `String` vs `&str`, tuples, arrays, `type` aliases |
| 03 | `lessons/03_functions` | `functions` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (190 L) | Statements vs expressions, implicit/early `return`, `!` never type, recursion, `fn` pointers |
| 04 | `lessons/04_control_flow` | `control_flow` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (402 L) | `if` expressions, `match` guards/ranges, `loop` with `break value`, `while`, `for`, `enum Event`, loop labels |
| 05 | `lessons/05_ownership` | `ownership` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (336 L) | Move semantics, `Copy`, `.clone()`, `&T` / `&mut T`, aliasing rules, `Vec` & `HashMap` ownership |
| 06 | `lessons/06_structs` | `structs` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (373 L) | Structs, update syntax `..`, tuple/unit structs, `&self`/`&mut self`/`self` methods, `#[derive(...)]` |
| 07 | `lessons/07_enums_and_pattern_matching` | `enums_and_pattern_matching` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (361 L) | Enum variants + `impl`, `Option`, `@` range bindings, `if let`, `while let`, `?`, `Order` state machine |
| 08 | `lessons/08_option_and_result` | `option_and_result` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (350 L) | `Option` & `Result` combinators, custom `ConfigError`, `.map_err()`, `.ok_or_else()`, `main() -> Result` |
| 09 | `lessons/09_collections` | `collections` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (290 L) | `Vec<T>`, UTF-8 `String`, `HashMap::entry()`, iterator adapters, `sort_by` + `then_with` |
| 10 | `lessons/10_traits_and_generics` | `traits_and_generics` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (330 L) | Traits, default methods, generic bounds & `where`, conditional `impl`, `fmt::Display`, `Box<dyn Shape>` |
| 11 | `lessons/11_modules_and_crates` | `modules_and_crates` | 2024 | None | `lib.rs`, `domain.rs`, `store.rs`, `report.rs`, `main.rs`, `bin/summarize.rs` | `mod`, `pub` privacy, `pub use` re-exports, `crate::`/`super::`, lib+multi-bin, `#[cfg(test)]` |
| 12 | `lessons/12_iterators_and_closures` | `iterators_and_closures` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (355 L) | Capture modes, `Fn`/`FnMut`/`FnOnce`, `impl Fn`, custom `Iterator` (`Counter`), lazy pipelines, `filter_map` |
| 13 | `lessons/13_lifetimes` | `lifetimes` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (332 L) | `'a` annotations, elision rules 1–3, `'static`, `Excerpt<'a>`/`Pair<'a>`, anonymous `'_`, zero-copy parser |
| 14 | `lessons/14_smart_pointers` | `smart_pointers` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (398 L) | `Box<T>`, recursive `List`, `Deref`/`Drop` (`MyBox<T>`), `Rc<T>`, `RefCell<T>`, `Rc<RefCell<T>>` |
| 15 | `lessons/15_async_and_concurrency` | `async_and_concurrency` | 2024 | None | `Cargo.toml`, `README.md`, `src/main.rs` (390 L) | `thread::spawn`, `thread::scope`, `mpsc`, `Arc<Mutex<T>>`, `async`/`await`, `Future::poll`, `Pin`, `Waker::noop()` |
| 16 | `lessons/16_your_first_axum_server` | `your_first_axum_server` | 2024 | `axum 0.8`, `serde`, `tokio`, `tower` | `Cargo.toml`, `README.md`, `src/main.rs` (678 L) | `Router`, `Path`/`Query`/`Json`/`State`, `IntoResponse`, `Arc<Mutex<TaskStore>>`, `oneshot` testing |
| 17 | `lessons/17_serde_and_serde_json` | `serde_and_serde_json` | 2024 | `serde`, `serde_json` | `Cargo.toml`, `README.md`, `src/main.rs` (506 L) | `#[serde(...)]` attrs, `flatten`, `transparent`, 4 enum tagging modes, `Value`/`json!`, strict errors |
| 18 | `lessons/18_routing_and_handlers` | `routing_and_handlers` | 2024 | `axum 0.8 (macros)`, `serde`, `tokio`, `tower` | `Cargo.toml`, `README.md`, `src/main.rs` (1186 L) | `MethodRouter`, `.nest`/`.merge`, `{*rest}`, `FromRef`, custom `IntoResponse`, `from_fn_with_state`, `route_layer` |
| 19 | `lessons/19_axum_postgres_and_crud` | `axum_postgres_and_crud` | 2024 | `axum`, `serde`, `tokio`, `tower`, `sqlx 0.9`, `chrono` | `Cargo.toml`, `README.md`, `migrations/...sql`, `src/main.rs` (1008 L) | `PgPool`, `sqlx::migrate!`, `FromRow`, `RETURNING`, `AppError -> IntoResponse`, `pool.begin()` tx |
| 20 | `lessons/20_s3_object_storage` | `s3_object_storage` | 2024 | `aws-sdk-s3`, `aws-smithy-types`, `axum (multipart)`, `futures`, `serde`, `tokio`, `tower` | `Cargo.toml`, `README.md`, `src/main.rs` (1362 L) | S3 `Client`, `Multipart` upload, `ByteStream` + `try_unfold` streaming download, presigned URLs, multipart upload API |
| 21 | `lessons/21_rate_limiting_redis` | `rate_limiting_redis` | 2024 | `axum`, `redis 1`, `serde`, `tokio`, `tower` | `Cargo.toml`, `README.md`, `src/main.rs` (1072 L) | Redis `ConnectionManager`, Lua `OnceLock<Script>` sliding window, multi-dimension limits, fail-open middleware |
| 22 | `lessons/22_jwt_auth` | `jwt_auth` | 2024 | `axum`, `serde`, `serde_json`, `tokio`, `tower`, `sqlx 0.9`, `redis 1`, `jsonwebtoken 12`, `argon2`, `sha2` | `Cargo.toml`, `README.md`, `src/main.rs` (1679 L) | Argon2id hashing, HS256 JWT, `FromRequestParts` (`CurrentUser`), `GETDEL` refresh rotation, password reset tokens |
| 23 | `lessons/23_openapi_swagger` | `openapi_swagger` | 2024 | `axum`, `serde`, `serde_json`, `tokio`, `tower`, `utoipa 6`, `utoipa-swagger-ui 10` | `Cargo.toml`, `README.md`, `src/main.rs` (979 L) | `ToSchema`, `#[utoipa::path]`, `#[derive(OpenApi)]`, vendored `SwaggerUi`, spec drift & `$ref` checks |
| 24 | `lessons/24_rbac` | `rbac` | 2024 | `axum`, `serde`, `serde_json`, `tokio`, `tower`, `argon2` | `Cargo.toml`, `README.md`, `src/main.rs` (1378 L) | Dynamic RBAC (`BTreeMap`/`BTreeSet`), wildcard `grants()`, 401 vs 403 discipline, runtime role management |
| 25 | `lessons/25_multi_tenancy` | `multi_tenancy` | 2024 | `axum`, `serde`, `serde_json`, `tokio`, `tower`, `argon2` | `Cargo.toml`, `README.md`, `src/main.rs` (1977 L) | Pooled multi-tenancy, `X-Tenant-ID` vs `X-Platform-Key`, tenant-bound tokens, suspension kill switch |

---

## 3. Dependency Ecosystem Summary

| Crate | Version | Used In Lessons | Purpose |
|-------|---------|-----------------|---------|
| `axum` | `0.8` | 16, 18, 19, 20, 21, 22, 23, 24, 25 | HTTP router, extractors, middleware, `IntoResponse`, `multipart` (20), `macros` (18) |
| `tokio` | `1` | 16, 18, 19, 20, 21, 22, 23, 24, 25 | Async runtime (`rt-multi-thread`, `macros`, `net` in 16) |
| `tower` | `0.5` | 16, 18, 19, 20, 21, 22, 23, 24, 25 | `ServiceExt::oneshot` in-process HTTP testing (`util`) |
| `serde` | `1` | 16, 17, 18, 19, 20, 21, 22, 23, 24, 25 | `Serialize` / `Deserialize` derive macros & attributes |
| `serde_json` | `1` | 17, 22, 23, 24, 25 | JSON parsing, `Value`, `json!` |
| `sqlx` | `0.9` | 19, 22 | Async PostgreSQL `PgPool`, `FromRow`, migrations (`19`), transactions |
| `chrono` | `0.4` | 19 | `DateTime<Utc>` with `serde` |
| `aws-sdk-s3` / `aws-smithy-types` | `1` | 20 | S3 object operations, presigning, `ByteStream` |
| `futures` | `0.3` | 20 | `stream::try_unfold` for streaming S3 downloads |
| `redis` | `1` | 21, 22 | `ConnectionManager`, Lua `Script`, `GETDEL` / `SADD` / `SMEMBERS` |
| `jsonwebtoken` | `12` | 22 | HS256 JWT `encode` / `decode` (`rust_crypto`) |
| `argon2` | `0.5` | 22, 24, 25 | Argon2id password hashing & PHC verification |
| `sha2` | `0.10` | 22 | SHA-256 hashing for single-use password reset tokens |
| `utoipa` / `utoipa-swagger-ui` | `6` / `10` | 23 | OpenAPI 3.1 schema generation & vendored Swagger UI |

---

## 4. Notable Findings, Discrepancies, & Production Improvements Identified

Every lesson was inspected directly at the source level. These real findings should be surfaced in RustVault's Topic pages, Project Explorer notes, and Error Cookbook rather than glossed over:

### Discrepancies Between README/Comments and Source Code
1. **Lesson 01 (`src/main.rs:80-81`):** `let spaces = spaces.len(); println!("'{spaces}' has length {spaces}");` shadows `spaces` to `usize`, printing `'3' has length 3`. Also `constants()` (`L109`) computes `seconds_in_a_day` with `let` rather than `const`.
2. **Lesson 02 (`README.md:51`):** "What's next" points to Lesson 04 instead of Lesson 03 (`functions`). Exercise 2 (`README.md:39`) writes `7.0 / 2.0 * 2 == 7.0`, which fails type checking without `2.0`.
3. **Lesson 09 (`README.md:7,17`):** Mentions `vec![value; count]` and `.collect()` into `HashMap`, neither of which appears in `src/main.rs` (only `Vec` and `String` are collected).
4. **Lesson 17 (`README.md:17`, `src/main.rs:135`):** Documents `skip_deserializing`, though `ApiUser` (`L146-160`) only uses `skip_serializing` and `skip`.
5. **Lesson 18 (`README.md:18`, `src/main.rs:287-288`):** States `NestedPath<String>` returns tail segments as a `Vec`; in Axum, `NestedPath` provides the matched prefix string.
6. **Lesson 20 (`README.md:674-676` vs `src/main.rs:874-875`):** Prose shows `/files/{key}`, while the router uses wildcard `/files/{*key}` and `/presigned/{*key}`. Also `upload_file` (`L903-909`) buffers via `field.bytes().await` rather than streaming uploads.
7. **Lesson 21 (`README.md:22,26`):** Tour uses prefix `rl21:ua:<agent>`, middleware uses `rl21:user-agent:<agent>`; `capstone()` (`L445-545`) prints results without `assert_eq!`.
8. **Lesson 25 (`README.md:10,208` vs `src/main.rs:81`):** Simplifies `User` back to a single `role: String` rather than Lesson 24's multi-role `BTreeMap<_, BTreeSet<String>>`.

### Production Trade-offs & Code-Level Limitations Worth Documenting
- **Unvalidated numeric/path inputs:**
  - `Account::deposit`/`withdraw` (`06_structs/src/main.rs:312-323`) accept negative `i64` cents.
  - `Excerpt::new` (`13_lifetimes/src/main.rs:203-208`) slices `&whole[start..end]` directly (can panic on invalid UTF-8 boundaries).
  - `upload_file` (`20_s3_object_storage/src/main.rs:903-917`) interpolates unsanitized `field.file_name()` into `"uploads/{file_name}"`.
  - `PageQuery.per_page` in Lessons 18–19 is unclamped (`page.saturating_sub(1) * per_page` in Lesson 18 `L806` can overflow `u32`).
- **Blocking / Mutex across slow operations:**
  - Lessons 24 (`L1055-1063`) and 25 (`L1629-1640`) hold `Mutex<Store>` across synchronous Argon2id verification, blocking concurrent requests (and creating a noisy-neighbor hazard in multi-tenant Lesson 25).
  - Lesson 22 runs Argon2id directly on Tokio async worker threads rather than `spawn_blocking`.
- **Error handling & `.unwrap()` / `.expect()`:**
  - Lessons 01–14 are mostly panic-free except intentional demos (`01` L84, `02` L177, `07` L125–126, `08` L166).
  - Lesson 19 (`AppError::Database` `L782`) and Lesson 20 (`ApiError::S3` `L853`) return raw internal error strings to clients in HTTP 500 bodies.
  - Lesson 22 request handlers call `.expect("db query")` / `.expect("redis")` on runtime I/O instead of mapping to HTTP 500.
- **TOCTOU / Consistency:**
  - Lesson 22 `reset_password` (`L1252-1286`) checks `used_at` in Rust and runs two separate `UPDATE`s without a transaction.
  - Lesson 21 `client_ip` (`L810-823`) trusts `X-Forwarded-For`, and an empty header yields `""` which bypasses the IP check (`L742`).

---

## 5. Architecture Implications for RustVault

1. **Automated Project Indexing:** `cargo metadata --no-deps --format-version 1` cleanly enumerates all 25+ workspace members, their `Cargo.toml` dependencies, targets (`bin`, `lib`), and manifest paths. A Node indexing script in `reference-app/` can parse `Cargo.toml`, `README.md`, and `src/` file trees so newly added workspace lessons appear in the Project Explorer automatically.
2. **Traceable Excerpts:** Every topic and project entry in `reference-content/` can cite exact workspace paths (`lessons/19_axum_postgres_and_crud/src/main.rs#L752-L786`) and distinguish *Repository Excerpts* from *General Reference / Production Idioms*.
3. **Preservation Guarantee:** All 25 crates under `lessons/` and the root `Cargo.toml` remain completely untouched; `reference-app/`, `reference-content/`, and `docs/reference/` live alongside them.
