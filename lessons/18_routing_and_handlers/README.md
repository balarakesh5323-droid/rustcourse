# Lesson 18 — Routing and Handlers

Lesson 16 built a server in one go. This lesson takes the routing layer
apart and rebuilds it deliberately: every extractor shape, every router
combinator, middleware, and the state-type machinery underneath — with
real HTTP requests fired at in-process routers (`oneshot`, no TCP, no
ports). Two modes, like Lesson 16: the guided tour by default, or
`--serve` for the capstone on `http://127.0.0.1:3001`.

## Concepts covered

| Concept | Key idea |
|---|---|
| `Path<T>` | `{name}` segments deserialize into `String`, tuples (URL order), structs (field names must match param names), or typed values (`Path<u32>`). Bad input = rejection (4xx), the handler never runs. |
| `Query<T>` | serde over serde_urlencoded — Lesson 17's derives with the same strictness. Required vs `Option` vs `#[serde(default)]`. Escape hatches: `RawQuery` (untouched string, never rejected) and `HashMap` (everything). |
| `MethodRouter` | One path, many methods: chain `get(...).post(...)`, widen with `any`, narrow with `on(MethodFilter::PUT.or(...))`. Wrong method on a known path = **405 + `Allow` header**, not 404 — and `MethodRouter::fallback` replaces even that. |
| `nest` / `merge` | Routers compose. `nest` strips the prefix; `merge` glues side by side. Same state type required on both sides; `nest("/")` panics; `merge` panics if both sides have a fallback (`reset_fallback` first). |
| Tail captures | `/{*rest}` swallows the whole remainder, slashes included — file servers and proxies. `NestedPath` gives segments instead of one string. |
| Handler anatomy | `async fn(extractors...) -> impl IntoResponse`. Parts extractors (State/Path/Query/HeaderMap/Uri/Method/Extension) in any order; the ONE body extractor (Json/String/Form) last. |
| Custom `IntoResponse` | A response type is just a trait impl (Lesson 10): `Html` in nine lines. Tuples compose: `(StatusCode, [(header, value)], body)`. |
| `Router<S>` / `with_state` | `Router<S>` = "still needs an S"; `.with_state(...)` completes it to `Router<()>` — what `serve`/`oneshot` require. State inference flows backward from the handlers. |
| `FromRef` | `State<T>` needs `T: FromRef<S>`. Blanket impl for the same type; substates (`State<PostStore>` on `Router<AppState>`) are a two-line manual impl. |
| Middleware | `from_fn_with_state(state, f)` — extractors, `Request`, `Next`; skip `next.run` to short-circuit (auth gates). `Extension` carries data middleware stamps onto the request. |
| `layer` vs `route_layer` | `layer` wraps routes AND the fallback; `route_layer` wraps routes only — so auth can't turn a 404 into a 401. Both wrap only routes that exist at the call site. |

## Real-world notes

- The 405/`Allow` contract is what browser preflight (CORS) and API
  clients rely on. "Path exists, method doesn't" must never be a 404.
- Rejections are the validation layer: `Path<u32>` on `/age/thirty` is
  a 400 with no handler code and no `if` statements. Validate in the
  types, handle the rest in the handler.
- `nest` + one `.with_state` at the very end is the standard pattern for
  large apps: sub-routers stay `Router<AppState>`, the root completes
  them. (The capstone: posts routes → `/api/v1` → fallback → serve.)
- A nest's fallback is its own: unmatched paths *inside* `/api/v1` hit
  the nested router's fallback, not the root's. Give both the same
  shape or you'll ship two error formats.
- `route_layer` for auth, `layer` for observability (request ids,
  logging, metrics). Auth via `layer` converts every 404 into a 401 —
  an information leak and a debugging trap.
- Middleware state comes from the LAYER (`from_fn_with_state`), not the
  router — a middleware section's router can be `Router<()>` even while
  the capstone's is stateful.
- Beyond this lesson: `tower-http` (TraceLayer, CorsLayer,
  CompressionLayer — ready-made layers), `EnsureCancelSafe`/timeouts,
  and hand-written `Layer`+`Service` impls when `from_fn` isn't enough.

## Run it

From the repository root:

```bash
cargo run -p routing_and_handlers             # the guided tour
cargo run -p routing_and_handlers -- --serve  # the capstone, for real, on :3001
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The non-extractor argument.** In `handler_shapes()`, uncomment the
   `Session` probe — a handler argument with no `FromRequestParts` impl.
   Read `error[E0277]`: the `Handler<_, _>` bound fails, and the
   `#[axum::debug_handler]` attribute already on the probe (this
   lesson's `Cargo.toml` enables axum's `macros` feature for exactly
   this) makes rustc's note name the culprit argument: *"Function
   argument is not a valid axum extractor"* — plus a help list of every
   type that *is* a valid extractor. Comment it back.
2. **The missing `FromRef`.** In `state_and_refs()`, uncomment the
   `Config` probe: a handler taking `State<Config>` next to
   `State<AppState>` on a `Router<AppState>`, with no
   `impl FromRef<AppState> for Config` anywhere. The
   `#[axum::debug_handler(state = AppState)]` attribute checks the
   handler against that state and rustc names the bound precisely:
   `error[E0277]: the trait bound Config: FromRef<AppState> is not
   satisfied` — and the help even points at the `PostStore` impl as
   your template. Fix it with the two-line impl. Comment it back.
3. **Nest at the root.** In `nesting_and_merging()`, uncomment the
   `nest("/", ...)` probe. Panics at registration time:
   `Nesting at the root is no longer supported. Use merge instead.`
   There's no prefix to strip — `merge` is the tool for "put this at /".
   Comment it back.
4. **Two fallbacks, one merge.** Uncomment the `a.merge(b)` probe —
   both routers define a custom fallback. Panics:
   ``Cannot merge two `Router`s that both have a fallback``. axum
   refuses to guess which wins; `reset_fallback()` makes the choice
   explicit. Comment it back.
5. **Extend the capstone.** Add `PUT /api/v1/posts/{id}` (replace title
   and tag; 200 with the updated post, or 404 JSON). Chain it onto the
   existing `/{id}` MethodRouter — and rerun the self-test: it's your
   regression suite.
6. **A custom extractor (stretch).** Write `BearerToken(String)` with a
   manual `impl FromRequestParts` that reads the `Authorization` header
   and rejects with 401 when it's missing or doesn't start with
   `Bearer `. Use it on a route instead of the `require_auth`
   middleware — same gate, but now it's typed data the handler receives.
   (Hint: the trait is in `axum::extract`; `Rejection` can be any
   `IntoResponse` — even `StatusCode`.)

## What's next

You can now build the routing layer of any HTTP API in Rust with
intent: typed extraction at the door, composed routers, middleware
where it belongs. Lesson 19 gives the capstone's in-memory store a
real backend — axum + Postgres via `sqlx`: pools, migrations, bind
parameters, transactions, and the full CRUD contract (201/200/404/204)
served over the very routers you built here. Beyond that, the menu
(rough order of payoff): `tower-http`'s ready-made layers, auth done
properly (sessions/JWT as an extractor + middleware pair), and
integration tests. The server is no longer the hard part — what you
build on it is.
