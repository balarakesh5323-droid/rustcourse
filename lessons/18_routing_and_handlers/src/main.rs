// ============================================================================
// Lesson 18 — Routing and Handlers
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p routing_and_handlers             # the guided tour
//     cargo run -p routing_and_handlers -- --serve  # the real server
//
// Lesson 16 built a whole server in one go. This lesson takes the
// routing layer apart and rebuilds it deliberately — every extractor,
// every router combinator, every middleware hook — firing REAL requests
// at in-process routers (the `oneshot` trick from Lesson 16: no TCP, no
// ports, until you ask for `--serve`).
//
// Callbacks:
//   - a Router is a tower Service; oneshot drives it           (Lesson 16)
//   - Path/Query/Json deserialization is serde + your derives  (Lesson 17)
//   - handlers are async fns                                   (Lesson 15)
//   - IntoResponse and FromRef are traits you can impl         (Lesson 10)
//   - shared mutable state is a Mutex behind Clone             (Lessons 14/15)
//
// TWO MODES:
//
//   default      The guided tour: eight sections, each with its own
//                router and a scripted "client session".
//   -- --serve   Skip the tour and serve the capstone API for real on
//                http://127.0.0.1:3001 until Ctrl-C.
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

use axum::{
    Json, Router,
    body::Body,
    extract::{Extension, FromRef, Path, Query, RawQuery, Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{MethodFilter, any, get, on, post},
};
use serde::{Deserialize, Serialize};
use tower::ServiceExt; // <- oneshot: how this lesson tests routers (Lesson 16)

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    url_params().await;
    query_params().await;
    method_routers().await;
    nesting_and_merging().await;
    handler_shapes().await;
    state_and_refs().await;
    middleware_tour().await;
    capstone().await;

    println!("That's the routing layer, end to end.");
    println!("    cargo run -p routing_and_handlers -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// URL PARAMS — `{name}` segments become typed values via `Path<T>`.
/// Four shapes, one rule: T must deserialize from the captured strings
/// (Lesson 17's machinery, segment by segment):
///
///   Path<String>      one param, as-is
///   Path<(A, B)>      tuple — position in the URL = position in the tuple
///   Path<Struct>      struct — FIELD NAMES must match param names
///   Path<u32>         typed — "thirty" is rejected before your handler
///
/// The last one is the point of the section: extraction failures are
/// REJECTIONS, not panics — the handler never runs, the client gets a
/// 4xx, and the server keeps serving.
async fn url_params() {
    println!("== URL params: Path<T> ==");

    let app = Router::new()
        .route("/users/{id}", get(user_by_id))
        .route("/users/{id}/posts/{post_id}", get(user_post))
        .route("/shop/{region}/orders/{order_id}", get(order_line))
        .route("/age/{age}", get(user_age));

    let (status, body) = hit(app.clone(), Method::GET, "/users/ada", None).await;
    println!("  GET /users/ada              -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/users/ada/posts/7", None).await;
    println!("  GET /users/ada/posts/7      -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/shop/eu/orders/42", None).await;
    println!("  GET /shop/eu/orders/42      -> {status} {body}");

    // Typed extraction: "thirty" is not a u32 — serde fails, the Path
    // extractor REJECTS, and the handler never sees the request:
    let (status, body) = hit(app.clone(), Method::GET, "/age/thirty", None).await;
    println!("  GET /age/thirty             -> {status} {body:?}");

    println!();
    println!("The classic Path<Struct> bug: the route says {{order_id}} but the");
    println!("struct field says `id` -> same 400 as above. Names are the");
    println!("contract between the URL and your types.");

    println!();
}

/// QUERY PARAMS — `?a=1&b=2` becomes typed data via `Query<T>`, which
/// is serde over serde_urlencoded: your Lesson 17 derives, same rules
/// (required vs Option vs default, strict types). Plus the two escape
/// hatches: `RawQuery` (untouched string) and a `HashMap` (everything).
async fn query_params() {
    println!("== Query params: Query<T> ==");

    let app = Router::new()
        .route("/search", get(search))
        .route("/raw", get(raw))
        .route("/all", get(all_params));

    // required + optional + defaulted, all in one struct:
    let (status, body) = hit(
        app.clone(),
        Method::GET,
        "/search?q=rust&page=2&sort=likes",
        None,
    )
    .await;
    println!("  GET /search?q=rust&page=2&sort=likes -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/search?q=rust", None).await;
    println!("  GET /search?q=rust                    -> {status} {body}");

    // `q` is required — missing means rejection, handler never runs:
    let (status, _) = hit(app.clone(), Method::GET, "/search", None).await;
    println!("  GET /search (no q)                    -> {status}");

    // Lesson 17's strictness applies here too: "abc" is not a u32:
    let (status, _) = hit(app.clone(), Method::GET, "/search?q=rust&page=abc", None).await;
    println!("  GET /search?q=rust&page=abc           -> {status} (strict serde!)");

    // RawQuery: the query string exactly as it arrived — Option<String>,
    // never rejected (no query -> None):
    let (status, body) = hit(app.clone(), Method::GET, "/raw?a=1&b=two", None).await;
    println!("  GET /raw?a=1&b=two                    -> {status} {body}");
    let (status, body) = hit(app.clone(), Method::GET, "/raw", None).await;
    println!("  GET /raw (no query)                   -> {status} {body}");

    // Grab everything as a map when the shape isn't known up front:
    let (status, body) = hit(app.clone(), Method::GET, "/all?x=1&y=2", None).await;
    println!("  GET /all?x=1&y=2                      -> {status} {body}");

    println!();
    println!("Query rejection is the same story as Path: 4xx, handler skipped.");
    println!("Validation lives in the TYPES, not in if-statements inside");
    println!("handlers — serde did the checking for you.");

    println!();
}

/// METHOD ROUTERS — `get`, `post`, ... build a `MethodRouter`: one path,
/// many methods. Chain them, widen with `any`, narrow with
/// `on(MethodFilter)`, and replace the default 405 with
/// `MethodRouter::fallback`.
///
/// The 405 matters: "path exists, method doesn't" is a DIFFERENT
/// failure than "path doesn't exist" — and axum tells the client which
/// methods ARE allowed via the `Allow` header.
async fn method_routers() {
    println!("== MethodRouter: chains, filters, 405 ==");

    let app = Router::new()
        .route("/items", get(list_items).post(create_item)) // chained
        .route("/items/{id}", get(get_item).delete(delete_item))
        .route("/mirror", any(mirror)) // answers EVERY method
        .route(
            "/archive",
            on(MethodFilter::PUT.or(MethodFilter::PATCH), archive), // custom set
        );

    let (status, body) = hit(app.clone(), Method::GET, "/items", None).await;
    println!("  GET    /items       -> {status} {body}");

    let (status, body) = hit(
        app.clone(),
        Method::POST,
        "/items",
        Some(r#"{"name":"book"}"#),
    )
    .await;
    println!("  POST   /items       -> {status} {body}");

    // Path exists, method doesn't -> 405, with an Allow header listing
    // what IS allowed on this path:
    let request = Request::builder()
        .method(Method::DELETE)
        .uri("/items")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _body) = drive(app.clone(), request).await;
    println!(
        "  DELETE /items       -> {status}  Allow: {:?}",
        headers.get(header::ALLOW).and_then(|v| v.to_str().ok())
    );

    // any() answers every method, even exotic ones:
    let (status, body) = hit(app.clone(), Method::PUT, "/mirror", None).await;
    println!("  PUT    /mirror      -> {status} {body}");

    // on(MethodFilter::PUT.or(...)): a custom method set —
    let (status, body) = hit(app.clone(), Method::PATCH, "/archive", None).await;
    println!("  PATCH  /archive     -> {status} {body}");

    // GET /archive: the PATH matched but the method isn't in the filter:
    let (status, _) = hit(app.clone(), Method::GET, "/archive", None).await;
    println!("  GET    /archive     -> {status} (path exists, method filtered out)");

    // MethodRouter::fallback — instead of a bare 405 on a wrong method,
    // answer with YOUR handler:
    let legacy = Router::new().route("/legacy", get(modern).fallback(legacy_method_fallback));
    let (status, body) = hit(legacy, Method::POST, "/legacy", None).await;
    println!("  POST   /legacy      -> {status} {body}");

    println!();
    println!("405 vs 404 is a real API contract: clients (and browsers'");
    println!("preflight) read both the status and the Allow header.");

    println!();
}

/// NESTING AND MERGING — routers compose. `nest` mounts a sub-router
/// under a prefix (and strips it before the sub-router sees the path);
/// `merge` glues routers side by side. Rules that bite:
///
///   - nest and merge require the SAME state type on both sides —
///     stateful subtrees get their `.with_state(...)` at the very end
///     (the capstone does exactly this)
///   - nest at "/" panics — there's no prefix to strip; use merge
///   - merge panics if BOTH routers define a fallback — reset one first
///
/// `{*rest}` is the tail capture: it swallows the whole remainder,
/// slashes included (for file servers, proxies, legacy URLs).
async fn nesting_and_merging() {
    println!("== Nesting and merging ==");

    // A nested router is just a Router — and it can nest in turn:
    let admin = Router::new()
        .route("/stats", get(stats))
        .route("/users/{id}", get(admin_user));
    let api = Router::new()
        .nest("/admin", admin)
        .route("/posts/{id}", get(nested_post));

    let app = Router::new()
        .nest("/api/v1", api)
        .route("/files/{*rest}", get(serve_file))
        .merge(Router::new().route("/healthz", get(health)));

    let (status, body) = hit(app.clone(), Method::GET, "/api/v1/admin/stats", None).await;
    println!("  GET /api/v1/admin/stats     -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/api/v1/admin/users/9", None).await;
    println!("  GET /api/v1/admin/users/9   -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/api/v1/posts/3", None).await;
    println!("  GET /api/v1/posts/3         -> {status} {body}");

    // The tail capture gets the WHOLE remainder, slashes included:
    let (status, body) = hit(app.clone(), Method::GET, "/files/2026/12/report.pdf", None).await;
    println!("  GET /files/2026/12/report.pdf -> {status} {body}");

    // merge: side-by-side composition, no prefix stripping:
    let (status, body) = hit(app.clone(), Method::GET, "/healthz", None).await;
    println!("  GET /healthz                -> {status} {body}");

    println!();
    println!("Tip: for the tail, `NestedPath<String>` hands you the segments");
    println!("as a Vec instead of one string — same capture, parsed shape.");

    // Exercise 3: nesting at the ROOT panics at registration time.
    // Uncomment and watch (then comment it back):
    //
    // let _app: Router<()> = Router::new().nest("/", Router::new().route("/x", get(stats)));
    // -> panic: Nesting at the root is no longer supported. Use merge instead.

    // Exercise 4: merge refuses two routers that BOTH define a custom
    // fallback — which one should win? axum says: you decide, explicitly.
    // Uncomment and watch (then comment it back):
    //
    // let a: Router<()> = Router::new().route("/a", get(stats)).fallback(|| async { "a's fallback" });
    // let b: Router<()> = Router::new().route("/b", get(stats)).fallback(|| async { "b's fallback" });
    // let _merged = a.merge(b);
    // -> panic: Cannot merge two `Router`s that both have a fallback
    //    (fix: `a.reset_fallback()` before merging, or keep one fallback)

    println!();
}

/// HANDLER SHAPES — the anatomy of every handler in this lesson:
///
///   async fn name(extractors...) -> impl IntoResponse
///
/// Extractor ORDER rules (they bite exactly once in your career):
///   - parts extractors (State, Path, Query, HeaderMap, Uri, Method,
///     Extension, ...) read the request WITHOUT consuming the body —
///     any order, any number
///   - body extractors (Json, String, Bytes, Form) CONSUME the body —
///     there can be only ONE, and it must come LAST
///
/// Return side: anything implementing `IntoResponse` (Lesson 10's
/// trait, Lesson 16's shapes). You can impl it yourself — `Html`
/// below is a whole response type in nine lines.
async fn handler_shapes() {
    println!("== Handler shapes: extractors in, IntoResponse out ==");

    let app = Router::new()
        .route("/inspect", post(inspect))
        .route("/page", get(html_page))
        .route("/teapot", get(teapot));

    // A hand-built request: POST + query + a custom header. The handler
    // pulls four parts extractors out of it — none consume the body:
    let request = Request::builder()
        .method(Method::POST)
        .uri("/inspect?debug=1&note=hi")
        .header("x-api-key", "secret123")
        .body(Body::empty())
        .unwrap();
    let (status, _headers, body) = drive(app.clone(), request).await;
    println!("  POST /inspect?debug=1&note=hi -> {status} {body}");

    let (status, headers, body) = drive(
        app.clone(),
        Request::builder()
            .method(Method::GET)
            .uri("/page")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    println!(
        "  GET  /page                    -> {status} content-type: {:?} {body}",
        headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
    );

    let (status, body) = hit(app.clone(), Method::GET, "/teapot", None).await;
    println!("  GET  /teapot                  -> {status} {body}");

    // Exercise 1: a handler argument that is NOT an extractor. Uncomment
    // and read the error (then comment it back):
    //
    // #[derive(Debug)]
    // struct Session; // no FromRequestParts impl — not an extractor!
    // #[axum::debug_handler]
    // async fn session_check(session: Session) -> String { format!("{session:?}") }
    // let _app: Router = Router::new().route("/session", get(session_check));
    // -> error[E0277]: the trait bound `fn(Session) -> _ {session_check}:
    //    Handler<_, _>` is not satisfied — and (thanks to the attribute,
    //    which this lesson's Cargo.toml enables via axum's "macros"
    //    feature) rustc's note names the culprit argument directly:
    //    "Function argument is not a valid axum extractor", with a help
    //    list of every type that DOES implement FromRequestParts.

    println!();
    println!("Order rule in one line: parts extractors anywhere, the ONE");
    println!("body extractor (Json/String/Form) last. `Next`-style middleware");
    println!("follows the same rule (section 7).");

    println!();
}

/// STATE — `Router<S>` reads as "a router that still needs an S".
/// Handlers that take `State<T>` pin S down; `.with_state(state)` hands
/// it over and the router becomes complete — `Router<()>` — which is
/// what `serve` (and this lesson's `oneshot`) require.
///
/// `State<T>` extracts when `T: FromRef<S>` — "how to get a T out of
/// an S". axum's blanket impl covers the same type (`T: Clone =>
/// T: FromRef<T>`); everything else is a two-line manual impl
/// (Lesson 10): `State<PostStore>` on a `Router<AppState>` below.
async fn state_and_refs() {
    println!("== State: Router<S>, State<T>, FromRef ==");

    let app: Router<()> = Router::new()
        .route("/full", get(echo_full_state))
        .route("/sub", get(echo_substate))
        .route("/add", post(add_demo_post))
        .with_state(AppState {
            posts: PostStore::default(),
            version: String::from("v18"),
        });

    let (status, body) = hit(app.clone(), Method::GET, "/full", None).await;
    println!("  GET  /full -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::POST, "/add", None).await;
    println!("  POST /add  -> {status} {body}");

    // The store persisted between requests: clones of PostStore share
    // one Mutex (Lessons 14/15's Arc<Mutex<T>>, one level tucked away):
    let (status, body) = hit(app.clone(), Method::GET, "/full", None).await;
    println!("  GET  /full -> {status} {body}");

    let (status, body) = hit(app, Method::GET, "/sub", None).await;
    println!("  GET  /sub  -> {status} {body}");

    println!();
    println!("Exercise 2: State<T> only compiles when T: FromRef<S> for the");
    println!("router's state. Uncomment (then comment it back):");
    //
    // #[derive(Clone)]
    // struct Config; // no FromRef<AppState> impl anywhere
    // #[axum::debug_handler(state = AppState)] // tell the macro which S to check against
    // async fn show_config(
    //     State(_state): State<AppState>, // pins the router's state type...
    //     State(_cfg): State<Config>,     // ...and THIS one has no FromRef<AppState>
    // ) -> String {
    //     String::from("config")
    // }
    //
    // let app: Router<AppState> = Router::new(); // PIN the state type
    // let _app = app.route("/config", get(show_config));
    // -> error[E0277]: the trait bound `Config: FromRef<AppState>` is not satisfied
    //    rustc's help even points at the fix: "the trait `FromRef<AppState>`
    //    is implemented for `PostStore`" — the impl above is the template.

    println!();
}

/// MIDDLEWARE — tower layers, axum style. `from_fn_with_state(state, f)`
/// turns an async fn into a `Layer`: extractors first (resolved against
/// the state you baked into the LAYER), then `Request`, then `Next`.
/// `next.run(req)` calls the rest of the stack; skip it and you've
/// short-circuited (the auth gate below).
///
/// `layer` vs `route_layer` — the difference you'll actually care about:
///
///   - `layer`:       wraps every existing route AND the fallback
///   - `route_layer`: wraps routes ONLY — auth can't turn a 404 into
///     a 401 (the classic footgun)
///
/// Both only wrap routes that exist AT THE CALL — declare first, layer
/// after.
///
/// The request-id middleware shows `Extension`: data middleware stamps
/// onto the request, handlers pull out with `Extension<T>`.
async fn middleware_tour() {
    println!("== Middleware: from_fn, Next, Extension ==");

    let counter = Arc::new(AtomicUsize::new(0));

    let app = Router::new()
        .route("/whoami", get(whoami))
        .fallback(not_found_plain)
        // routes only: the fallback stays OUTSIDE the auth gate
        .route_layer(middleware::from_fn_with_state(
            counter.clone(),
            require_auth,
        ))
        // everything: routes, fallback, and rejections from layers below —
        // so every response gets stamped, 401s included
        .layer(middleware::from_fn_with_state(counter.clone(), request_id));

    // No Authorization header -> the auth middleware short-circuits.
    // Note the x-request-id: request_id's layer wraps even THIS rejection.
    let (status, headers, body) = drive(
        app.clone(),
        Request::builder()
            .method(Method::GET)
            .uri("/whoami")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    println!(
        "  GET /whoami (no auth) -> {status} {body:?}  x-request-id: {:?}",
        headers
            .get(REQUEST_ID_HEADER.clone())
            .and_then(|v| v.to_str().ok())
    );

    // With it -> handler runs, and echoes the Extension the middleware
    // stamped onto the request:
    let request = Request::builder()
        .method(Method::GET)
        .uri("/whoami")
        .header(header::AUTHORIZATION, "let-me-in")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = drive(app.clone(), request).await;
    println!(
        "  GET /whoami (authed)  -> {status} {body:?}  x-request-id: {:?}",
        headers
            .get(REQUEST_ID_HEADER.clone())
            .and_then(|v| v.to_str().ok())
    );

    // The fallback is NOT behind route_layer: auth never ran, so a
    // missing route is a clean 404 — not a 401. (With `layer` instead
    // of `route_layer` here, this would be a 401. That's the whole
    // difference.)
    let (status, headers, body) = drive(
        app,
        Request::builder()
            .method(Method::GET)
            .uri("/nope")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    println!(
        "  GET /nope (fallback)  -> {status} {body:?}  x-request-id: {:?}",
        headers
            .get(REQUEST_ID_HEADER.clone())
            .and_then(|v| v.to_str().ok())
    );

    println!();
    println!("The counter keeps climbing across requests (req-0001, 0002, ...");
    println!("): middleware runs per-request, state lives in the layer.");

    println!();
}

/// CAPSTONE — everything combined into one app:
///
///   GET    /api/v1/posts          list   (?page=&per_page=&tag= filter)
///   POST   /api/v1/posts          create (201)
///   GET    /api/v1/posts/{id}     fetch  (200 / 404 JSON)
///   DELETE /api/v1/posts/{id}     remove (204 / 404)
///   GET    /api/v1/health         health (reads the FULL state)
///   ...    anything else          JSON 404 fallback
///
/// Structure: posts routes -> nested under /api/v1 -> top-level
/// fallback. State: AppState { posts, version } with a FromRef
/// substate — handlers pick `State<PostStore>` or `State<AppState>`
/// depending on how much they need.
///
/// This exact app is what `-- --serve` puts on http://127.0.0.1:3001.
async fn capstone() {
    println!("== Capstone: a nested, paginated post API ==");

    let app = build_capstone();

    show(app.clone(), Method::GET, "/api/v1/health", None).await;

    // Create three posts:
    show(
        app.clone(),
        Method::POST,
        "/api/v1/posts",
        Some(r#"{"title":"routing is fun","tag":"axum"}"#),
    )
    .await;
    show(
        app.clone(),
        Method::POST,
        "/api/v1/posts",
        Some(r#"{"title":"nest all the things","tag":"axum"}"#),
    )
    .await;
    show(
        app.clone(),
        Method::POST,
        "/api/v1/posts",
        Some(r#"{"title":"serde recap","tag":"rust"}"#),
    )
    .await;

    // List: defaults, then a filter, then real pagination:
    show(app.clone(), Method::GET, "/api/v1/posts", None).await;
    show(app.clone(), Method::GET, "/api/v1/posts?tag=axum", None).await;
    show(
        app.clone(),
        Method::GET,
        "/api/v1/posts?per_page=2&page=2",
        None,
    )
    .await;

    // One post, then delete it, then it's gone:
    show(app.clone(), Method::GET, "/api/v1/posts/1", None).await;
    show(app.clone(), Method::DELETE, "/api/v1/posts/2", None).await;
    show(app.clone(), Method::GET, "/api/v1/posts/2", None).await;

    // The fallback answers in the same JSON shape as everything else:
    show(app.clone(), Method::GET, "/api/v1/nope", None).await;
    show(app, Method::GET, "/totally/other", None).await;

    println!();
    println!("  (exercises 5 and 6 in README.md extend this API — the self-test");
    println!("   above is your regression suite: rerun after every change.)");

    println!();
}

/// SERVE MODE — `cargo run -p routing_and_handlers -- --serve`. Same
/// router as the capstone; a real TCP listener in front of it (Lesson
/// 15's tokio, Lesson 16's pattern). Port 3001, so Lesson 16's server
/// and this one can run side by side. Runs until Ctrl-C.
async fn serve_for_real() {
    let app = build_capstone();

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3001").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3001: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real ==");
    println!();
    println!("  GET    /api/v1/posts          list   (?page=&per_page=&tag=)");
    println!("  POST   /api/v1/posts          create body: {{\"title\":\"...\",\"tag\":\"...\"}}");
    println!("  GET    /api/v1/posts/{{id}}     fetch  (200 / 404 JSON)");
    println!("  DELETE /api/v1/posts/{{id}}     remove (204 / 404)");
    println!("  GET    /api/v1/health         health");
    println!();
    println!("  try:  curl \"http://127.0.0.1:3001/api/v1/posts?tag=axum\"");
    println!();
    println!("serving on http://127.0.0.1:3001 — Ctrl-C to stop");

    axum::serve(listener, app).await.unwrap();
}

// ============================================================================
// The capstone app
// ============================================================================

/// Build the post API. Note the return type: `Router` (= `Router<()>`)
/// — after `.with_state(...)` the router is missing NOTHING, which is
/// exactly what `axum::serve` (and `drive`) require. The nest happens
/// BEFORE with_state: `nest` requires the same state type on both
/// sides, so stateful subtrees stay stateful until the very end.
fn build_capstone() -> Router {
    let v1 = Router::new()
        .route("/posts", get(list_posts).post(create_post))
        .route("/posts/{id}", get(get_post).delete(delete_post))
        .route("/health", get(health_check))
        // unmatched paths INSIDE the nest fall to the nest's own
        // fallback — the top-level one only sees paths that never
        // entered /api/v1 at all. Give both the same shape:
        .fallback(not_found_json);

    Router::new()
        .nest("/api/v1", v1)
        .fallback(not_found_json)
        .with_state(AppState::default())
}

/// The whole application state. Handlers that need only the store take
/// `State<PostStore>` (via FromRef below); handlers that need more take
/// `State<AppState>` directly.
#[derive(Clone)]
struct AppState {
    posts: PostStore,
    version: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            posts: PostStore::default(),
            version: String::from("v1"),
        }
    }
}

/// The substate extraction: "how do I get a PostStore out of an
/// AppState?". A two-line manual impl (Lesson 10) — axum's blanket
/// impl only covers the same type (`T: Clone => T: FromRef<T>`).
impl FromRef<AppState> for PostStore {
    fn from_ref(state: &AppState) -> Self {
        state.posts.clone()
    }
}

/// One post. Serialize for responses, the NewPost twin for requests
/// (Lesson 16's pattern: clients never send `id`).
#[derive(Clone, Serialize)]
struct Post {
    id: u32,
    title: String,
    tag: String,
}

#[derive(Deserialize)]
struct NewPost {
    title: String,
    tag: String,
}

/// Query params for the list endpoint. `default = "fn"` (Lesson 17)
/// keeps old clients working: `?page=&per_page=` absent -> 1 / 10.
#[derive(Deserialize)]
struct PageQuery {
    #[serde(default = "default_page")]
    page: u32,
    #[serde(default = "default_per_page")]
    per_page: u32,
    tag: Option<String>,
}

fn default_page() -> u32 {
    1
}

fn default_per_page() -> u32 {
    10
}

/// The paginated envelope the list endpoint answers with.
#[derive(Serialize)]
struct Page<T> {
    page: u32,
    per_page: u32,
    total: usize,
    items: Vec<T>,
}

/// One JSON error shape for the whole API.
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The health payload.
#[derive(Serialize)]
struct Health {
    status: &'static str,
    version: String,
}

/// The shared store: Lessons 14/15's Mutex-behind-Clone, with the lock
/// as an implementation detail. Every handler gets a clone via
/// `State`; the Mutex makes it safe across concurrent requests. Guard
/// discipline (Lesson 16): lock, touch, drop — never across an `.await`.
#[derive(Clone, Default)]
struct PostStore {
    inner: Arc<Mutex<PostData>>,
}

#[derive(Default)]
struct PostData {
    posts: Vec<Post>,
    next_id: u32,
}

impl PostStore {
    fn add(&self, title: String, tag: String) -> Post {
        let mut data = self.inner.lock().unwrap();
        data.next_id += 1;
        let post = Post {
            id: data.next_id,
            title,
            tag,
        };
        data.posts.push(post.clone());
        post
    }

    fn get(&self, id: u32) -> Option<Post> {
        self.inner
            .lock()
            .unwrap()
            .posts
            .iter()
            .find(|post| post.id == id)
            .cloned()
    }

    fn delete(&self, id: u32) -> bool {
        let mut data = self.inner.lock().unwrap();
        let before = data.posts.len();
        data.posts.retain(|post| post.id != id);
        data.posts.len() != before
    }

    fn len(&self) -> usize {
        self.inner.lock().unwrap().posts.len()
    }

    /// One page of posts, optionally filtered by tag.
    fn page(&self, page: u32, per_page: u32, tag: Option<&str>) -> (Vec<Post>, usize) {
        let data = self.inner.lock().unwrap();
        let matching: Vec<&Post> = data
            .posts
            .iter()
            .filter(|post| tag.is_none_or(|want| post.tag == want))
            .collect();
        let total = matching.len();
        let skip = (page.saturating_sub(1) * per_page) as usize;
        let items = matching
            .into_iter()
            .skip(skip)
            .take(per_page as usize)
            .cloned()
            .collect();
        (items, total)
    }
}

// ============================================================================
// Section handlers — every one is just an async fn (Lesson 15)
// ============================================================================

// -- section 1: URL params --

async fn user_by_id(Path(id): Path<String>) -> String {
    format!("user {id}")
}

async fn user_post(Path((_user_id, post_id)): Path<(String, u32)>) -> String {
    format!("post {post_id}")
}

#[derive(Deserialize)]
struct OrderPath {
    region: String,
    order_id: u32,
}

async fn order_line(Path(params): Path<OrderPath>) -> String {
    format!("order {} in {}", params.order_id, params.region)
}

async fn user_age(Path(age): Path<u32>) -> String {
    format!("age: {age}")
}

// -- section 2: query params --

#[derive(Deserialize)]
struct SearchQuery {
    q: String,         // required — missing -> 400
    page: Option<u32>, // optional — absent -> None
    #[serde(default)]
    sort: String, // defaulted — absent -> ""
}

async fn search(Query(params): Query<SearchQuery>) -> String {
    format!(
        "q={:?} page={:?} sort={:?}",
        params.q, params.page, params.sort
    )
}

async fn raw(RawQuery(query): RawQuery) -> String {
    format!("raw query: {query:?}")
}

async fn all_params(Query(params): Query<HashMap<String, String>>) -> String {
    // (len + one key — HashMap order is random, don't print the map)
    format!("{} params, x={:?}", params.len(), params.get("x"))
}

// -- section 3: method routers --

async fn list_items() -> &'static str {
    "items: [book, pen]"
}

#[derive(Deserialize, Serialize)]
struct ItemIn {
    name: String,
}

async fn create_item(Json(item): Json<ItemIn>) -> (StatusCode, Json<ItemIn>) {
    (StatusCode::CREATED, Json(item))
}

async fn get_item(Path(id): Path<u32>) -> String {
    format!("item {id}")
}

async fn delete_item(Path(id): Path<u32>) -> StatusCode {
    if id == 1 {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn mirror(method: Method, uri: Uri) -> String {
    format!("{method} {uri} — any() answers everything")
}

async fn archive(method: Method) -> String {
    format!("{method} archived")
}

async fn modern() -> &'static str {
    "the modern handler (GET /legacy)"
}

async fn legacy_method_fallback() -> String {
    String::from("MethodRouter::fallback caught the wrong method")
}

// -- section 4: nesting and merging --

async fn stats() -> &'static str {
    "stats: 42 users, 7 posts"
}

async fn admin_user(Path(id): Path<u32>) -> String {
    format!("admin view of user {id}")
}

async fn nested_post(Path(id): Path<u32>) -> String {
    format!("post {id} via /api/v1")
}

async fn serve_file(Path(rest): Path<String>) -> String {
    format!("serving {rest}")
}

async fn health() -> &'static str {
    "ok"
}

// -- section 5: handler shapes --

/// Parts extractors in any order — none of them touch the body:
async fn inspect(
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Query(params): Query<HashMap<String, String>>,
) -> Json<BTreeMap<&'static str, String>> {
    let mut summary = BTreeMap::new();
    summary.insert("method", method.to_string());
    summary.insert("uri", uri.path().to_owned());
    summary.insert(
        "x-api-key",
        headers
            .get("x-api-key")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("(none)")
            .to_owned(),
    );
    summary.insert(
        "debug",
        params
            .get("debug")
            .cloned()
            .unwrap_or_else(|| "(none)".into()),
    );
    Json(summary)
}

/// A response type of your own: `IntoResponse` is just a trait
/// (Lesson 10) — implement it once, use it anywhere.
struct Html(String);

impl IntoResponse for Html {
    fn into_response(self) -> Response {
        ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], self.0).into_response()
    }
}

async fn html_page() -> Html {
    Html(String::from("<h1>hello</h1>"))
}

/// Tuples compose too: (status, header-pairs, body) — the header array
/// is an IntoResponseParts, the body an IntoResponse:
async fn teapot() -> (StatusCode, [(&'static str, &'static str); 1], String) {
    (
        StatusCode::IM_A_TEAPOT,
        [("retry-after", "60")],
        String::from("the tea is fine, thanks"),
    )
}

// -- section 6: state and FromRef --

async fn echo_full_state(State(state): State<AppState>) -> String {
    format!(
        "full state: {} ({} posts)",
        state.version,
        state.posts.len()
    )
}

/// The substate: State<PostStore> on a Router<AppState>, via the
/// manual FromRef impl above.
async fn echo_substate(State(store): State<PostStore>) -> String {
    format!("substate via FromRef: {} post(s)", store.len())
}

async fn add_demo_post(State(store): State<PostStore>) -> String {
    let post = store.add(String::from("hello"), String::from("demo"));
    format!("added post {} ({})", post.id, post.title)
}

// -- section 7: middleware --

/// What the middleware stamps onto the request; handlers pull it out
/// with `Extension<T>` (needs Clone + Send + Sync + 'static).
#[derive(Clone)]
struct RequestId(String);

static REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

/// Middleware #1: stamp every request with an id. The `State` here
/// resolves against the state baked into the LAYER
/// (`from_fn_with_state`), not the router's — which is why the router
/// in this section needs no `.with_state` at all.
async fn request_id(
    State(counter): State<Arc<AtomicUsize>>,
    mut req: Request,
    next: Next,
) -> Response {
    let n = counter.fetch_add(1, Ordering::SeqCst) + 1;
    let id = RequestId(format!("req-{n:04}"));
    req.extensions_mut().insert(id.clone());

    let mut response = next.run(req).await;
    if let Ok(value) = HeaderValue::from_str(&id.0) {
        response
            .headers_mut()
            .insert(REQUEST_ID_HEADER.clone(), value);
    }
    response
}

/// Middleware #2: the classic auth gate. Not calling `next.run` means
/// the handler NEVER runs — that's short-circuiting, and it's how
/// auth, rate limits, and maintenance modes are built.
async fn require_auth(headers: HeaderMap, req: Request, next: Next) -> Response {
    let authorized = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == "let-me-in");

    if authorized {
        next.run(req).await
    } else {
        (
            StatusCode::UNAUTHORIZED,
            "missing or bad Authorization header",
        )
            .into_response()
    }
}

/// The Extension comes back out as typed data:
async fn whoami(Extension(id): Extension<RequestId>) -> String {
    format!("you are {}", id.0)
}

async fn not_found_plain(uri: Uri) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("no route for {uri}"))
}

// -- section 8: capstone handlers --

async fn list_posts(
    State(store): State<PostStore>,
    Query(page): Query<PageQuery>,
) -> Json<Page<Post>> {
    let (items, total) = store.page(page.page, page.per_page, page.tag.as_deref());
    Json(Page {
        page: page.page,
        per_page: page.per_page,
        total,
        items,
    })
}

/// Needs the FULL state — well, almost: the store plus whatever else
/// a creation path might use. `State<AppState>` when in doubt:
async fn create_post(
    State(state): State<AppState>,
    Json(new): Json<NewPost>,
) -> (StatusCode, Json<Post>) {
    (
        StatusCode::CREATED,
        Json(state.posts.add(new.title, new.tag)),
    )
}

/// Two outcomes, two shapes — `Response` lets a handler return either
/// via `.into_response()` (Lesson 16):
async fn get_post(State(store): State<PostStore>, Path(id): Path<u32>) -> Response {
    match store.get(id) {
        Some(post) => (StatusCode::OK, Json(post)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: format!("no post with id {id}"),
            }),
        )
            .into_response(),
    }
}

async fn delete_post(State(store): State<PostStore>, Path(id): Path<u32>) -> StatusCode {
    if store.delete(id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn health_check(State(state): State<AppState>) -> Json<Health> {
    Json(Health {
        status: "ok",
        version: state.version.clone(),
    })
}

async fn not_found_json(uri: Uri) -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorBody {
            error: format!("no route for {uri}"),
        }),
    )
}

// ============================================================================
// Helpers — this lesson's testing toolkit (Lesson 16's, one level up)
// ============================================================================

/// Fire ONE request at a router and read the response. A Router is a
/// tower Service, so `oneshot` (tower's ServiceExt) drives it directly
/// — no TCP involved. `drive` keeps the response headers too, which
/// this lesson needs for the Allow and x-request-id assertions.
async fn drive(app: Router, request: Request) -> (StatusCode, HeaderMap, String) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

/// The workhorse: fire a request, get (status, body). Sets
/// Content-Type when there's a body — axum's Json extractor REQUIRES
/// it (Lesson 16: 415 without).
async fn hit(app: Router, method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let request = builder
        .body(Body::from(body.unwrap_or_default().to_owned()))
        .unwrap();
    let (status, _headers, text) = drive(app, request).await;
    (status, text)
}

/// Fire a request AND print it as one line: `GET /tasks -> 200 OK []`.
/// The capstone's scripted session is just a sequence of these.
async fn show(app: Router, method: Method, uri: &str, body: Option<&str>) {
    let (status, text) = hit(app, method.clone(), uri, body).await;
    let body = if text.is_empty() { "(no body)" } else { &text };
    println!(
        "  {:<7} {:<28} -> {} {}",
        method.as_str(),
        uri,
        status,
        body
    );
}
