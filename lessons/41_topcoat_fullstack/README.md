# Lesson 41: Full-Stack Rust with Topcoat (`tokio-rs/topcoat`)

> **What this teaches:** Build full-stack server-rendered web apps and JSON APIs in pure Rust using **Topcoat** (`#[layout]`, `#[page]`, `#[component]`, `view!`, `module_router!()`, `module_param!`, `#[route]`, `signal`, `$(...)`, `#[shard]`, and `#[procedure]`), plus how to test the entire stack in memory with `Router::handle(...)`.

---

## Core Concepts

| Topcoat Primitive | Purpose | Used in `src/main.rs` |
|---|---|---|
| `module_router!()` | Derives URLs automatically from Rust module nesting (`/`, `/notes/{note_id}`, `/api/notes`) | `app::router` |
| `.with(store)` + `context::<T>(cx)` | Injects shared `Arc<RwLock<_>>` state cleanly into layouts, pages, shards, procedures, and JSON routes | `NoteStore` |
| `#[layout]` + `Slot<'_>` | Shared HTML shell (`<!DOCTYPE html>`, `<head>`, `<nav>`, `<main>(slot)</main>`) wrapping nested pages | `root_layout` |
| `#[page]` & `#[component]` | Typed async SSR handlers and reusable HTML view building blocks via `view!` | `home`, `note_card`, `notes::note_id::detail` |
| `signal(cx, ...)` & `$(...)` | Reactive client/server state (`likes`, `filter`, `quick_count`) compiled to JS expressions + SSR HTML | `home` (`@click`, `@input`, `:value`) |
| `#[shard]` | Server-rendered slice (`filtered_notes`) that re-renders over its own endpoint when signal inputs change | `filtered_notes` |
| `#[procedure]` | Typed async server RPC callable directly from a browser `@click=$(async |_e| ...)` handler | `create_quick_note` |
| `module_param!(note_id: u64 else bad_request)` | Path parameter extraction tied to module naming, returning `400 Bad Request` when parsing fails | `notes::note_id::detail` |
| `#[route(GET)]` / `#[route(POST)]` + `Json<T>` | Structured JSON REST handlers mounted alongside SSR pages on the same `Router` | `api::notes::{list, create}` |
| `RuntimeLayer` + `AssetConfig` | Enables interactive page/shard/procedure endpoints and resolves `topcoat::runtime::script()` | `resolve_assets()` + `RuntimeLayer::new()` |

---

## Real-World Notes

- **Standalone runs vs. bundled static assets:** In a full Topcoat build with its asset bundler, `AssetBundle::load()` loads `assets/manifest.toml` from next to the binary. In this lesson crate (`cargo run` / `cargo test`), `resolve_assets()` falls back cleanly to a `Manifest` containing `topcoat::runtime::SCRIPT.id()` so SSR HTML and runtime markers render out of the box without extra build tools.
- **No `#[unwrap]` ambiguity on `note_id(cx)?`:** Path extractors validate at runtime and propagate `400 Bad Request` automatically via `module_param!(pub note_id: u64 else bad_request)`.
- **Security boundary for signals, shards, and procedures:** Values restored by `signal()` on the server and arguments passed to `#[shard]` / `#[procedure]` arrive from the browser—treat them as untrusted user input and validate them server-side.
- **Same binary, SSR + JSON:** `Router` unifies `#[page]`, `#[shard]`, `#[procedure]`, and `#[route]` handlers so HTML pages and `/api/*` endpoints share exact domain types (`Note`) and shared state (`NoteStore`).

---

## Run & Verify

```powershell
# Default guided tour: executes real in-process HTTP requests against Router::handle(...)
cargo run -p topcoat_fullstack

# Live HTTP server on http://127.0.0.1:3000 (override port via $env:PORT)
cargo run -p topcoat_fullstack -- --serve

# Run all integration/unit tests (in-memory, zero ports bound)
cargo test -p topcoat_fullstack

# Lint with Clippy
cargo clippy -p topcoat_fullstack --all-targets -- -D warnings
```

---

## Suggested Exercises

1. **Delete endpoint + RBAC check:** Add `#[route(DELETE)]` or a `#[procedure] delete_note(cx: &Cx, id: u64)` that deletes a note and updates `NoteStore`.
2. **Shard validation & empty state:** Update `filtered_notes` to also support filtering by `category` using a second `signal(cx, || "all".to_owned())`.
3. **Custom 404 status on missing note:** Return an error response (`Err(...)` with `StatusCode::NOT_FOUND`) when `store.find(id)` returns `None` in `/notes/{note_id}`, and add a `#[tokio::test]` asserting `StatusCode::NOT_FOUND`.
