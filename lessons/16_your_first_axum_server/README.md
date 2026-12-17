# Lesson 16 — Your First Axum Server

Fifteen lessons of values, ownership, types, errors, iterators, lifetimes,
smart pointers, and concurrency — and now a web server. This is the first
lesson with dependencies: **axum** (built on tokio + hyper + tower). Every
piece you need, you already own: handlers are async fns (15), a Router is
a lazy Service (12/15), shared state is `Arc<Mutex<T>>` (14/15), and
extractors are traits (10).

## Concepts covered

| Concept | Key idea |
|---|---|
| Handler | An `async fn`: extractors as arguments, an `IntoResponse` value as the return. Nothing else. |
| Router = Service | A `Router` implements tower's `Service` trait — feed it a `Request`, get a `Response`. `oneshot` drives it **in-process**: this lesson fires real requests with no TCP involved. |
| Routing | `get` / `post` / `patch` / `delete`, `{name}` capture segments, `.fallback` for everything else. Static routes beat captures when both match. |
| `{param}` syntax | axum 0.8.9 standard. The 0.7-era `:param` form **panics at registration** unless you opt out with `without_v07_checks()`. |
| `Path<T>` | `{id}` segments → typed values (`Path<u32>`, `Path<String>`, tuples for several). |
| `Query<T>` | `?a=1&b=2` → a serde struct; `Option` fields make params optional. |
| `Json<T>` | Request body → typed value. Requires `Content-Type: application/json` (else **415**); malformed JSON is rejected with **400** before the handler runs. |
| Responses | `String` → 200 text; `Json<T>` → 200 JSON; `StatusCode` alone (204); the `(StatusCode, T)` tuple — the workhorse; `Response<Body>` + `.into_response()` for mixed-outcome handlers. |
| `State<T>` | `.with_state(state)` + `State<T>` extractor. Here: `Arc<TaskStore>` wrapping `Mutex<StoreState>` — Lessons 14/15's pattern, shared across requests. |
| Guards in async | Never hold a `MutexGuard` across an `.await` — std's lock isn't tokio's. Scope guards to single statements (for real async workloads: `tokio::sync::Mutex`). |
| Rejections | Extractors answer bad input with 4xx automatically (400 for malformed JSON, 415 for a missing Content-Type) — typed error handling without `Result` plumbing in handlers. |
| 404 vs 405 | Fallback = no route matched. 405 = route exists, method doesn't. |
| Status semantics | 201 Created on POST, 204 No Content on successful DELETE, 404 for unknown ids — the self-test asserts the whole flow. |

## Real-world notes

- axum is tower + hyper + tokio in a trenchcoat: middleware is `.layer(...)`
  (tower-http gives you logging, CORS, auth, compression), and `axum::serve`
  is just tokio's listener driving your router.
- The in-memory store dies with the process. Real apps swap `TaskStore` for
  a database (sqlx, diesel) — the handler shapes don't change; that's the
  point of extractors.
- Extractor rejections are axum's typed-error story: handlers stay mostly
  infallible; failures are 4xx by construction. For *your* domain errors,
  return `Response` (or implement `IntoResponse` on an error enum).
- The `Content-Type: application/json` requirement is the #1 curl mistake —
  exercise 7 makes you feel it.
- Testing pattern worth stealing: `router.oneshot(request)` in a test is
  exactly what this lesson's `hit` helper does — no server, no port, full
  stack. (axum's own test docs recommend it.)
- axum's trait errors can be opaque — `Handler<_, _> is not satisfied`
  hides which bound actually failed. rustc's hint is `#[axum::debug_handler]`
  (axum's `macros` feature), which unpacks it; exercises 2 and 3 show both
  faces of this.
- Version note: written against axum 0.8.9 (`{param}` routes, `Router<S>`
  state param). Older 0.7 tutorials use `:param` and a stateless `Router`.

## Run it

From the repository root:

```bash
# the guided tour — every concept, real requests, then exit
cargo run -p your_first_axum_server

# the real thing — serves the capstone API on http://127.0.0.1:3000
cargo run -p your_first_axum_server -- --serve
```

(or press the run button next to `main` in RustRover for the tour)

## Exercises

1. **The route-conflict panic.** In `routing()`, uncomment the
   `conflicting` router — two names (`{id}` vs `{name}`) for the same
   capture slot. axum refuses **at registration time** and panics; read
   the message, then comment it back.
2. **The missing derive.** In `extractors()`, uncomment the `RawConfig`
   probe and read `error[E0277]`: the `Handler` bound "is not satisfied"
   — axum hides the real cause behind it, but `Json<T>` needs
   `T: Deserialize`, and `RawConfig` has no derive. (rustc's hint,
   `#[axum::debug_handler]`, unpacks the bound — it needs axum's
   `macros` feature.) Comment it back.
3. **The un-sendable return.** In `responses()`, uncomment the `Receipt`
   probe — same `error[E0277]` `Handler` shape, this time because the
   return type isn't `IntoResponse`, so axum has nothing to send.
   Comment it back.
4. **404 vs 405.** In `routing()`, write a `hit(...)` call for
   `DELETE /hello` (the path exists; only `get` is registered). Run it
   and note the status — then explain in a comment why it's NOT the
   fallback's 404. Delete your line when done.
5. **Status-code surgery.** In the capstone, change `create_task` to
   return `StatusCode::OK` instead of `CREATED`. Rerun the tour: the
   self-test line for `POST /tasks` changes — that's your regression
   suite working. Now argue with yourself about why 201 is the correct
   answer for creation, and put it back.
6. **Grow the schema.** Add a `priority: u8` field to `Task` (hint:
   `#[serde(default)]` keeps old request bodies valid), thread it
   through `NewTask`, `TaskStore::add`, and the self-test's JSON
   bodies — and let the compiler point you at every place that needs
   updating. That's serde + axum working as one system.
7. **The real server.** Run `cargo run -p your_first_axum_server --
   --serve`, then in another terminal:
   `curl http://127.0.0.1:3000/tasks` — then POST a task
   (`curl -X POST http://127.0.0.1:3000/tasks -H "Content-Type:
   application/json" -d "{\"title\":\"hello\"}"`). Now POST **without**
   the header and read the 415 — the rule from the `extractors()`
   section, live. Ctrl-C when done.

## What's next

Lesson 17 takes apart the JSON layer every server here uses: serde and
serde_json, every use case — the attribute family, enums in JSON,
`Value` traversal, error anatomy. After that, the menu (rough order of
payoff): middleware with tower-http (logging, CORS, auth), swapping
`TaskStore` for a real database with sqlx, adding tests with `oneshot`
(you've already written one), and deploying the result somewhere real.
Build something you actually want to use — that's the real last lesson.