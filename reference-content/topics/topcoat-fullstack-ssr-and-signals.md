---
id: "topcoat-fullstack-ssr-and-signals"
title: "Topcoat: Full-Stack SSR, Views & Signals"
shortDescription: "Build full-stack server-rendered Rust web apps and JSON APIs with tokio-rs/topcoat using view!, module_router!(), signal, $(...), #[shard], and #[procedure]."
category: "rust-backend-development"
difficulty: "intermediate"
tags: ["topcoat", "ssr", "fullstack", "view", "signals", "shard", "procedure", "module-routing"]
aliases: ["topcoat", "view!", "module_router", "signal", "shard", "procedure", "RuntimeLayer"]
prerequisites: ["axum-servers-routing-and-handlers", "async-concurrency-and-arc-mutex", "serde-serialization-and-json"]
related: ["macros-declarative-and-procedural", "axum-middleware-and-extractors", "modules-crates-and-workspaces"]
projects: ["41_topcoat_fullstack"]
lastUpdated: "2026-12-18"
officialDocs:
  - title: "tokio-rs/topcoat Repository"
    url: "https://github.com/tokio-rs/topcoat"
  - title: "topcoat Crate Documentation (docs.rs)"
    url: "https://docs.rs/topcoat"
---

## 1. Concept / Title
**Topcoat** (`tokio-rs/topcoat`) is an experimental full-stack Rust web framework that lets you write **server-rendered HTML**, **module-derived routing**, **JSON APIs**, and **browser-reactive expressions (`$(...)`)** in one Rust codebase—without switching to JavaScript or maintaining a separate frontend SPA.

## 2. Plain-English Intuition
Instead of building an Axum JSON backend *plus* a separate React/TypeScript frontend, Topcoat compiles your HTML markup (`view! { ... }`) and small reactive closures (`$(...)`) directly inside Rust functions. On the first request, the server evaluates everything into complete HTML (SSR). In the browser, Topcoat's lightweight runtime updates `$(...)` bindings locally on `signal` changes, re-renders `#[shard]` slices on the server when server data needs refreshing, and executes `#[procedure]` RPCs from browser event handlers.

## 3. Why It Exists / What Problem It Solves
- **Single-language full-stack ownership:** Domain structs (`Note`), validation, routing, SSR pages, and JSON APIs live in one Cargo workspace crate with compile-time type safety.
- **No manual route-table drift:** `module_router!()` derives URL paths straight from Rust's `mod` hierarchy (`/`, `/notes/{note_id}`, `/api/notes`), and `href!(...)` checks page links and path parameter types at compile time.
- **Progressive interactivity without an SPA build step:** `signal()` + `$(...)` + `#[shard]` + `#[procedure]` let you start with pure HTML and opt into client updates or partial server re-renders per interaction.

## 4. Mental Model / Diagram
```
HTTP Request (GET / or GET /notes/1 or POST /api/notes)
   └─▶ module_router!() + RuntimeLayer
         ├── #[page] / #[layout] ──▶ renders initial HTML + <!--::topcoat::signal(...)-->
         ├── #[shard]             ──▶ renders slice HTML; re-renders via dedicated shard endpoint
         ├── #[procedure]         ──▶ RPC endpoint called via .await inside @click=$(async |_e| ...)
         └── #[route(GET/POST)]   ──▶ standard JSON/text API using Json<T> & shared state
```

## 5. Minimal Code Example
```rust
use topcoat::{
    Result,
    context::Cx,
    router::{Router, RouterBuilderDiscoverExt, module_router, page},
    view::{View, component, view},
};

mod app {
    use super::*;

    pub fn router() -> Router {
        module_router!().discover().build()
    }

    #[component]
    async fn greeting(cx: &Cx, name: &str) -> Result<impl View> {
        let _ = cx;
        Ok(view! { <h1>"Hello, " (name) "!"</h1> })
    }

    #[page]
    async fn home(cx: &Cx) -> Result<impl View> {
        let _ = cx;
        Ok(view! {
            <!DOCTYPE html>
            <html>
                <body>
                    greeting(name: "Topcoat")
                </body>
            </html>
        })
    }
}
```

## 6. Realistic Repository Example (`41_topcoat_fullstack`)
In [lessons/41_topcoat_fullstack/src/main.rs](file:///c:/Users/balar/RustroverProjects/RustDemo/lessons/41_topcoat_fullstack/src/main.rs), `home` combines reactive browser `signal` values (`likes`, `filter`, `quick_count`), a `#[procedure]` RPC (`create_quick_note`), and a server `#[shard]` (`filtered_notes`), while `api::notes` exposes `#[route(GET)]` and `#[route(POST)]` JSON endpoints over the same `NoteStore`:

```rust
// Repository Excerpt — Reactive home page with procedure & shard (`41_topcoat_fullstack`)
#[page]
pub async fn home(cx: &Cx) -> Result<impl View> {
    let likes = signal(cx, || 0usize);
    let filter = signal(cx, String::new);
    let quick_count = signal(cx, || context::<NoteStore>(cx).list().len());

    Ok(view! {
        <section class="hero">
            <h1>"Topcoat Full-Stack Rust"</h1>
            <p>"Total stored notes: " $(quick_count.get())</p>
            <button @click=$(|_e| likes.increment())>
                "Applause (" $(likes.get()) ")"
            </button>
            <button @click=$(async |_e| {
                let total = create_quick_note("Client-triggered server note".to_owned()).await;
                quick_count.set(total);
            })>
                "Add Quick Note (Procedure)"
            </button>
            <input :value=$(filter.get()) @input=$(|e: Event| filter.set(e.target.value))>
        </section>
        filtered_notes(query: $(filter.get()))
    })
}
```

## 7. Anatomy & Rules
- **`cx: &Cx` parameter name matters:** Attribute macros (`#[layout]`, `#[page]`, `#[component]`, `#[shard]`, `#[procedure]`, `#[route(...)]`) require the first argument to literally be named `cx: &Cx` (use `let _ = cx;` if unused).
- **`module_router!()` placement:** Call `module_router!()` inside the root module of your route tree (`mod app`). Child modules map to path segments (`app::api::notes` -> `/api/notes`).
- **`module_param!` for dynamic segments:** `module_param!(pub note_id: u64 else bad_request);` turns `mod note_id` into `/notes/{note_id}`, returns `&u64` via `note_id(cx)?`, and automatically yields `400 Bad Request` on invalid input.
- **Layouts wrap nested pages via `Slot<'_>`:** `#[layout] async fn root_layout(cx: &Cx, slot: Slot<'_>)` inserts child page content with `(slot)`.
- **Component & link invocation in `view!`:** Call Rust components without angle brackets (`note_card(id: note.id, ...)`, `script()`, `link(href: href!(home), "All Notes")`), wrapping non-literal Rust expressions in parentheses `(title)`.
- **Runtime setup:** Add `.discover()` (to register `#[shard]`/`#[procedure]` endpoints), `.assets(...)` (for `script()`), and `.layer(RuntimeLayer::new())` to the `RouterBuilder`.

## 8. Common Mistakes & Pitfalls
1. **Forgetting `.assets(...)` when rendering `topcoat::runtime::script()`:** Calling `script()` without registering an `AssetConfig` panics at render time (`attempted to access the asset config`). Provide `AssetBundle::load()` or a fallback `Manifest` containing `SCRIPT.id()`.
2. **Passing standard `String` methods directly inside `$(...)`:** Runtime expressions compile to browser JS using surrogate types (`StringSurrogate`, `UsizeSurrogate`). Prefer `"literal".to_owned()` (implemented on `StrSurrogate`) rather than `.to_string()`.
3. **Trusting client-supplied signal or shard arguments:** Signal values restored on the server and arguments passed to `#[shard]` / `#[procedure]` come from HTTP requests sent by the client—validate and authorize inside the server handler every time.
4. **Calling `module_router!(app)` with an argument or omitting `module` scope in `href!`:** `module_router!()` takes zero arguments inside the root module, and `href!(note_id::detail, note_id: id)` requires `note_id` to be in scope.

## 9. Idiomatic Best Practices
- Share application state via `.with(store)` on `RouterBuilder` and read it with `context::<NoteStore>(cx)` rather than global `OnceLock` singletons.
- Wrap heavy partial UI regions (`filtered_notes`) in `#[shard]` instead of forcing full-page re-renders whenever a filter signal changes.
- Keep mutations behind `#[procedure]` or `#[route(POST)]` with explicit server validation, while letting pure UI state (`likes`, modal toggles) live purely in client `signal`s.
- Test the entire router in memory via `router.handle(request).await` so CI verifies routing, layout wrapping, parameter parsing, and JSON serialization without binding ports.

## 10. Ownership / Borrowing / Lifetime Implications
- Components receive borrowed props (`title: &str`, `category: &str`) during SSR so you do not clone strings just to pass them into subviews.
- Variables captured by `$(...)` are cloned/serialized as a snapshot for browser hydration, leaving the surrounding Rust scope free to keep borrowing or using them.
- `Router::handle(&self, req)` takes `&self` and returns `Response`, letting multiple `#[tokio::test]` cases share setup patterns safely and cleanly.

## 11. Async / Error / Concurrency Considerations
- Keep shared in-memory state locks (`RwLock`/`Mutex`) short-scoped inside `NoteStore` methods; never hold guards across `.await` points inside async handlers.
- Every Topcoat handler returns `topcoat::Result<...>`, converting errors cleanly into HTTP responses (with `400 Bad Request` for invalid `module_param!` segments, `404 Not Found` for unknown paths, and `405 Method Not Allowed` for unsupported verbs).

## 12. Performance & Production Tradeoffs
- **SSR first paint + zero bundler required for basic interactivity:** Unlike client-only SPAs, Topcoat ships complete semantic HTML on first byte, while `#[shard]` limits dynamic server work to the affected HTML slice.
- **Standalone vs. `topcoat` CLI bundle:** In production deployments, bundle static assets with Topcoat's bundler and serve them with `AssetBundle::load()` (content-hashed immutable URLs). For embedded demos or offline unit tests without an `assets/manifest.toml`, provide a manifest fallback mapping `SCRIPT.id()`.
- **Pre-1.0 ecosystem caveat:** `topcoat` (`0.12.x`) and its `runtime` module are explicitly marked experimental—pin exact crate versions in `Cargo.toml` when shipping real services.

## 13. Alternatives & Comparison
| Criterion | Topcoat (`0.12`) | Axum + Askama / Maud | Axum JSON + React SPA |
|---|---|---|---|
| Routing model | Module hierarchy (`module_router!()`) | Explicit `.route("/...", ...)` | Backend API routes + client router |
| Reactivity | `signal()` + `$(...)` + `#[shard]` / `#[procedure]` | HTMX or custom vanilla JS | Full client-side virtual DOM (React) |
| Toolchain | Pure Rust / Cargo | Pure Rust / Cargo | Cargo + Node.js + Vite/bundler |
| Ecosystem maturity | Experimental (`0.12`) | Mature & production-hardened | Mature & industry-standard |

## 14. Practice Drills / Checklist
- Run `cargo run -p topcoat_fullstack` to watch the in-process HTTP tour exercise `/`, `/notes/{note_id}`, and `/api/notes`.
- Add a `#[route(DELETE)]` handler or `#[procedure] delete_note(cx: &Cx, id: u64)` in `lessons/41_topcoat_fullstack/src/main.rs`.
- Extend `detail` under `notes::note_id` to return `StatusCode::NOT_FOUND` when `store.find(id)` is `None` and verify with a `#[tokio::test]`.
- Run `cargo test -p topcoat_fullstack` to confirm layout rendering, `module_param!` 400 validation, JSON POST/GET, and 404/405 behavior pass in memory.

## 15. Cross-References & Related Topics
- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)
- [Async Concurrency & Arc<Mutex<T>>](/topics/async-concurrency-and-arc-mutex)
- [Serde Serialization & JSON](/topics/serde-serialization-and-json)
- [Lesson 41: Topcoat Fullstack](/projects/41_topcoat_fullstack)

## 16. Official & Further Reading
- [tokio-rs/topcoat on GitHub](https://github.com/tokio-rs/topcoat)
- [topcoat API docs on docs.rs](https://docs.rs/topcoat)
