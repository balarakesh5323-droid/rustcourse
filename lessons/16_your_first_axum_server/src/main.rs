// ============================================================================
// Lesson 16 — Your First Axum Server
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p your_first_axum_server             # the guided tour
//     cargo run -p your_first_axum_server -- --serve  # the real server
//
// Fifteen lessons of values, ownership, types, errors, iterators,
// lifetimes, smart pointers, and concurrency — and now: a web server.
// This is the FIRST lesson with dependencies: axum (on tokio + hyper +
// tower). Everything else you already know applies:
//
//   - a handler is just an `async fn`                     (Lesson 15)
//   - a Router is a Service — lazy until driven           (Lessons 12/15)
//   - shared state is Arc<Mutex<T>>                      (Lessons 14/15)
//   - extractors are traits with impls                   (Lesson 10)
//
// TWO MODES:
//
//   default      The guided tour: every concept gets its own router, and
//                we fire REAL HTTP requests at it in-process (no TCP, no
//                port) and print every response. Exits cleanly.
//   -- --serve   Skip the tour and serve the capstone API for real on
//                http://127.0.0.1:3000 until Ctrl-C.
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Query, Request, State},
    http::{Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use tower::ServiceExt; // <- oneshot: how this lesson tests routers

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    why_axum();
    a_router_is_a_service().await;
    routing().await;
    extractors().await;
    responses().await;
    shared_state().await;
    capstone_todo_api().await;

    println!("That's the whole server. Ready for the real thing?");
    println!("    cargo run -p your_first_axum_server -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// WHY AXUM — a web framework, demystified. Every HTTP framework does
/// three things, and axum's whole API is just these three moves:
///
///   1. ROUTE   — match method + path to a handler
///   2. EXTRACT — pull typed data out of the request (Path, Query, Json, State)
///   3. REPLY   — turn the return value into a response (IntoResponse)
///
/// Under the hood: axum = tower (services + middleware) + hyper (HTTP) +
/// tokio (the runtime from Lesson 15). Nothing magic — composition.
fn why_axum() {
    println!("== Why axum ==");

    println!("  1. ROUTE   — method + path -> handler");
    println!("  2. EXTRACT — request -> typed values (Path, Query, Json, State)");
    println!("  3. REPLY   — return value -> response (IntoResponse)");
    println!();
    println!("Handlers are async fns (Lesson 15). A Router is a tower Service");
    println!("(Lesson 12's lazy iterators, Lesson 15's lazy futures). Shared");
    println!("state is Arc<Mutex<T>> (Lessons 14/15). You know all the pieces.");

    println!();
}

/// A ROUTER IS A SERVICE — the one insight that makes axum click. A
/// `Router` implements tower's `Service` trait: feed it a `Request`,
/// get a `Response`. That means you can drive it YOURSELF — no TCP, no
/// port, no browser. `oneshot` (from tower's ServiceExt) hands it one
/// request and awaits one response.
///
/// This is how the entire lesson works: every concept below builds a
/// real router and fires real requests at it. A real server does the
/// exact same thing — the only difference is where requests come from.
/// (It's also how you'd test a real axum app — see the axum test docs.)
async fn a_router_is_a_service() {
    println!("== A router is a Service: drive it yourself ==");

    let app = Router::new().route("/hello", get(hello));

    // Build a request, hand it to the router, read the response:
    let (status, body) = hit(app, Method::GET, "/hello", None).await;
    println!("  GET /hello -> {status} {body}");

    println!();
    println!("No network involved — the full HTTP stack (routing, extractors,");
    println!("responses) ran in-process. Run `-- --serve` later to put a TCP");
    println!("listener in front of the exact same idea.");

    println!();
}

/// ROUTING — `get`, `post`, `patch`, `delete` map methods to handlers;
/// `{name}` segments capture path parts; `.fallback` catches everything
/// else (404).
///
/// axum 0.8.9 note: `{name}` is the standard capture syntax. The old
/// `:name` form (0.7-era) panics at registration unless you opt out with
/// `without_v07_checks()` — current tutorials still show it, now you know.
async fn routing() {
    println!("== Routing: methods, captures, fallback ==");

    let app = Router::new()
        .route("/hello", get(hello))
        .route("/hello/{name}", get(hello_name))
        .fallback(not_found);

    // Static routes and captures can coexist — the static one wins
    // when both could match:
    let (status, body) = hit(app.clone(), Method::GET, "/hello", None).await;
    println!("  GET  /hello       -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/hello/ada", None).await;
    println!("  GET  /hello/ada   -> {status} {body}");

    // No route matches -> the fallback runs:
    let (status, body) = hit(app.clone(), Method::GET, "/nope", None).await;
    println!("  GET  /nope        -> {status} {body}");

    // Exercise 4: fire `DELETE /hello` at this app and read the status —
    // the path EXISTS but the method doesn't. That's not 404; it's its
    // own code (405). Write the `hit(...)` call, run it, and note the
    // difference between "no such route" and "wrong method" in a comment.

    // Two names for the same capture slot — axum refuses at registration
    // time. Uncomment and watch it PANIC (exercise 1):
    //
    // let conflicting: Router = Router::new()
    //     .route("/users/{id}", get(echo_path))
    //     .route("/users/{name}", get(echo_path));
    // -> panic: Invalid route "/users/{name}": Insertion failed due to
    //    conflict with previously registered route: /users/{id}

    println!();
}

/// EXTRACTORS — typed data out of the request:
///
///   Path<T>   — `{name}` segments, deserialized into T
///   Query<T>  — `?a=1&b=2`, deserialized into T (serde_urlencoded)
///   Json<T>   — the request body, deserialized into T
///
/// Two rules that bite everyone once:
///   - Json REQUIRES `Content-Type: application/json` — anything else is
///     rejected with 415 (the `hit` helper sets it for you).
///   - malformed input is rejected automatically: bad JSON -> 400
///     (see the demo below). The handler never sees it.
async fn extractors() {
    println!("== Extractors: Path, Query, Json ==");

    let app = Router::new()
        .route("/echo/{name}", get(echo_path))
        .route("/search", get(echo_query))
        .route("/items", post(echo_json));

    let (status, body) = hit(app.clone(), Method::GET, "/echo/ada", None).await;
    println!("  GET  /echo/ada                -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/search?q=rust&limit=3", None).await;
    println!("  GET  /search?q=rust&limit=3   -> {status} {body}");

    // Optional query params are Option fields — absent means None:
    let (status, body) = hit(app.clone(), Method::GET, "/search", None).await;
    println!("  GET  /search                  -> {status} {body}");

    let (status, body) = hit(
        app.clone(),
        Method::POST,
        "/items",
        Some(r#"{"name": "book", "qty": 2}"#),
    )
    .await;
    println!("  POST /items (valid JSON)      -> {status} {body}");

    // Malformed JSON never reaches the handler — extractor rejection:
    let (status, body) = hit(app.clone(), Method::POST, "/items", Some("{not json")).await;
    println!("  POST /items (malformed JSON)  -> {status} {body}");

    // A body type WITHOUT #[derive(Deserialize)] — uncomment and read
    // the error (exercise 2):
    //
    // struct RawConfig { host: String } // no derive!
    // async fn load_config(Json(cfg): Json<RawConfig>) -> String { cfg.host }
    // let app: Router = Router::new().route("/config", post(load_config));
    // -> error[E0277]: the trait bound `fn(Json<RawConfig>) -> ...
    //    {load_config}: Handler<_, _>` is not satisfied
    //    (the Handler bound fails because Json<T> needs T: Deserialize —
    //    rustc's own hint is `#[axum::debug_handler]`, which unpacks the
    //    real cause; it needs axum's "macros" feature)

    println!();
}

/// RESPONSES — the handler's return value IS the response, as long as
/// the type implements `IntoResponse`. The shapes you'll use 95% of the
/// time:
///
///   String / &str        — 200, text body
///   Json<T>              — 200, JSON body (T: Serialize)
///   StatusCode           — just a status (204 No Content, ...)
///   (StatusCode, T)      — status + body, the workhorse tuple
///   Response<Body>       — full control (headers, ...)
async fn responses() {
    println!("== Responses: IntoResponse shapes ==");

    let app = Router::new()
        .route("/text", get(plain_text))
        .route("/created", get(with_status))
        .route("/json", get(json_reply))
        .route("/gone", get(no_content));

    let (status, body) = hit(app.clone(), Method::GET, "/text", None).await;
    println!("  GET /text     -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/created", None).await;
    println!("  GET /created  -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/json", None).await;
    println!("  GET /json     -> {status} {body}");

    let (status, body) = hit(app.clone(), Method::GET, "/gone", None).await;
    println!("  GET /gone     -> {status} {body}");

    // A return type that ISN'T IntoResponse — uncomment and read the
    // error (exercise 3):
    //
    // struct Receipt; // no IntoResponse impl — axum can't send it
    // async fn print_receipt() -> Receipt { Receipt }
    // let app: Router = Router::new().route("/receipt", get(print_receipt));
    // -> error[E0277]: the trait bound `fn() -> ... {print_receipt}:
    //    Handler<_, _>` is not satisfied
    //    (same shape as exercise 2 — here the Handler bound fails because
    //    the RETURN type isn't IntoResponse)

    println!();
}

/// SHARED STATE — `.with_state(state)` hands every handler a clone of
/// the state; handlers pull it out with `State<T>`. The state here is
/// `Arc<Counter>` with a `Mutex<u32>` inside — Lessons 14/15's pattern,
/// now shared ACROSS REQUESTS. Each request is like a thread from the
/// last lesson: many concurrent callers, one value, Arc + Mutex.
///
/// The async rule (it will bite you later, not here): never hold a
/// MutexGuard across an `.await` — the lock is std's, not tokio's. The
/// handlers below scope the guard to a single statement.
async fn shared_state() {
    println!("== Shared state: Arc<Mutex<T>> behind State ==");

    let app = Router::new()
        .route("/visits", get(visit_count))
        .with_state(Arc::new(Counter::default()));

    // Three "different clients" hit the same counter — the store
    // persists between requests because the Arc outlives any one call:
    for _ in 0..3 {
        let (status, body) = hit(app.clone(), Method::GET, "/visits", None).await;
        println!("  GET /visits -> {status} {body}");
    }

    println!();
    println!("visit 4 would continue the count — the state lives in the");
    println!("router, not in any handler. (Exercise 6 in README.md: add a");
    println!("field to the capstone's store and watch the compiler point");
    println!("you at every place that needs updating.)");

    println!();
}

/// CAPSTONE — a task API with everything: five routes, path + query +
/// JSON extractors, shared mutable state, real status codes (201
/// Created, 204 No Content, 404 Not Found). Driven by a scripted
/// "client session" — the same sequence you'd curl in `--serve` mode.
///
/// This exact app is what `-- --serve` puts on http://127.0.0.1:3000.
async fn capstone_todo_api() {
    println!("== Capstone: a task API ==");
    println!();
    println!("GET/POST /tasks, GET/PATCH/DELETE /tasks/{{id}} — one shared");
    println!("store, driven like a real client would:");
    println!();

    let app = build_task_api();

    // Start empty:
    show(app.clone(), Method::GET, "/tasks", None).await;

    // Create two tasks — note 201 Created, not 200:
    show(
        app.clone(),
        Method::POST,
        "/tasks",
        Some(r#"{"title": "write lesson 16"}"#),
    )
    .await;
    show(
        app.clone(),
        Method::POST,
        "/tasks",
        Some(r#"{"title": "learn axum"}"#),
    )
    .await;

    // Fetch one by id:
    show(app.clone(), Method::GET, "/tasks/1", None).await;

    // Mark it done, then filter by the flag:
    show(
        app.clone(),
        Method::PATCH,
        "/tasks/1",
        Some(r#"{"done": true}"#),
    )
    .await;
    show(app.clone(), Method::GET, "/tasks?done=true", None).await;

    // Delete — 204 No Content — and the id is gone:
    show(app.clone(), Method::DELETE, "/tasks/2", None).await;
    show(app.clone(), Method::GET, "/tasks/2", None).await;

    // What's left:
    show(app, Method::GET, "/tasks", None).await;

    println!("  (exercises 5 and 6 in README.md change this API — the self-test");
    println!("   above is your regression suite: rerun after every change.)");

    println!();
}

/// SERVE MODE — `cargo run -p your_first_axum_server -- --serve`. Same
/// router as the capstone; now a real TCP listener sits in front of it
/// (Lesson 15's tokio). Runs until Ctrl-C.
async fn serve_for_real() {
    let app = build_task_api();

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3000").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3000: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real ==");
    println!();
    println!("  GET    /tasks          list tasks   (?done=true|false to filter)");
    println!("  POST   /tasks          create       body: {{\"title\": \"...\"}}");
    println!("  GET    /tasks/{{id}}    fetch one    (404 if unknown)");
    println!("  PATCH  /tasks/{{id}}    set done     body: {{\"done\": true}}");
    println!("  DELETE /tasks/{{id}}    remove       (204, or 404)");
    println!();
    println!("  try:  curl -X POST http://127.0.0.1:3000/tasks \\");
    println!(
        "          -H \"Content-Type: application/json\" -d \"{{\\\"title\\\":\\\"hello\\\"}}\""
    );
    println!();
    println!("serving on http://127.0.0.1:3000 — Ctrl-C to stop");

    axum::serve(listener, app).await.unwrap();
}

// ============================================================================
// The capstone app
// ============================================================================

/// Build the task API. Note the return type: `Router` (= `Router<()>`)
/// — after `.with_state(...)` the router is missing NOTHING, which is
/// exactly what `axum::serve` (and `hit`) require.
fn build_task_api() -> Router {
    Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .with_state(Arc::new(TaskStore::default()))
}

/// One task. `Serialize` for responses, `Deserialize` for requests,
/// `Clone` because the store hands out copies (Lesson 05: we clone the
/// data out rather than lending it — a guard must not escape the lock).
#[derive(Clone, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

/// What POST /tasks accepts — the client never sends `id` (the server
/// assigns it) or `done` (everything starts undone).
#[derive(Deserialize)]
struct NewTask {
    title: String,
}

/// What PATCH /tasks/{id} accepts.
#[derive(Deserialize)]
struct TaskPatch {
    done: bool,
}

/// Optional filter for GET /tasks: `?done=true` / `?done=false`.
#[derive(Deserialize)]
struct TaskFilter {
    done: Option<bool>,
}

/// JSON error bodies — one shape for every failure response.
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The shared store: Lesson 14/15's `Arc<Mutex<T>>`, wrapped so the
/// lock is an implementation detail. Every handler gets an `Arc` clone
/// via `State`; the Mutex makes the whole thing safe across concurrent
/// requests (Lesson 05's golden rule 1, enforced by locking).
#[derive(Default)]
struct TaskStore {
    state: Mutex<StoreState>,
}

#[derive(Default)]
struct StoreState {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskStore {
    fn add(&self, title: String) -> Task {
        let mut state = self.state.lock().unwrap();
        state.next_id += 1;
        let task = Task {
            id: state.next_id,
            title,
            done: false,
        };
        state.tasks.push(task.clone());
        task
    }

    fn get(&self, id: u32) -> Option<Task> {
        self.state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|task| task.id == id)
            .cloned()
    }

    fn set_done(&self, id: u32, done: bool) -> Option<Task> {
        let mut state = self.state.lock().unwrap();
        let task = state.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = done;
        Some(task.clone())
    }

    fn delete(&self, id: u32) -> bool {
        let mut state = self.state.lock().unwrap();
        let before = state.tasks.len();
        state.tasks.retain(|task| task.id != id);
        state.tasks.len() != before
    }

    fn list(&self, done: Option<bool>) -> Vec<Task> {
        self.state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .filter(|task| done.is_none_or(|want| task.done == want))
            .cloned()
            .collect()
    }
}

// ============================================================================
// Handlers — every one is just an async fn (Lesson 15)
// ============================================================================

async fn hello() -> &'static str {
    "hello from axum"
}

async fn hello_name(Path(name): Path<String>) -> String {
    format!("hello, {name}")
}

/// The fallback: no route matched. `Uri` is an extractor too — axum
/// hands you the requested URI.
async fn not_found(uri: Uri) -> (StatusCode, String) {
    (StatusCode::NOT_FOUND, format!("no route for {uri}"))
}

async fn echo_path(Path(name): Path<String>) -> String {
    format!("Path: {name}")
}

async fn echo_query(Query(params): Query<EchoQuery>) -> String {
    format!("Query: q={:?}, limit={:?}", params.q, params.limit)
}

#[derive(Deserialize)]
struct EchoQuery {
    q: Option<String>,
    limit: Option<u32>,
}

async fn echo_json(Json(item): Json<EchoItem>) -> String {
    format!("Json: {} x{}", item.name, item.qty)
}

#[derive(Deserialize)]
struct EchoItem {
    name: String,
    qty: u32,
}

async fn plain_text() -> String {
    String::from("just a String — 200 by default")
}

async fn with_status() -> (StatusCode, String) {
    (StatusCode::CREATED, String::from("made with 201"))
}

async fn json_reply() -> Json<Task> {
    Json(Task {
        id: 99,
        title: String::from("shipped as JSON"),
        done: false,
    })
}

/// 204: "done, and there's nothing to show for it" — the body is empty.
async fn no_content() -> StatusCode {
    StatusCode::NO_CONTENT
}

// -- shared state handlers --

#[derive(Default)]
struct Counter {
    hits: Mutex<u32>,
}

async fn visit_count(State(counter): State<Arc<Counter>>) -> String {
    // The guard lives for ONE statement — never across an .await:
    let count = {
        let mut hits = counter.hits.lock().unwrap();
        *hits += 1;
        *hits
    };
    format!("visit number {count}")
}

// -- capstone handlers --

async fn list_tasks(
    State(store): State<Arc<TaskStore>>,
    Query(filter): Query<TaskFilter>,
) -> Json<Vec<Task>> {
    Json(store.list(filter.done))
}

async fn create_task(
    State(store): State<Arc<TaskStore>>,
    Json(new): Json<NewTask>,
) -> (StatusCode, Json<Task>) {
    (StatusCode::CREATED, Json(store.add(new.title)))
}

/// Two outcomes, two shapes — `Response` (the full control shape) lets
/// a handler return either via `.into_response()`.
async fn get_task(State(store): State<Arc<TaskStore>>, Path(id): Path<u32>) -> Response {
    match store.get(id) {
        Some(task) => (StatusCode::OK, Json(task)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: format!("no task with id {id}"),
            }),
        )
            .into_response(),
    }
}

async fn update_task(
    State(store): State<Arc<TaskStore>>,
    Path(id): Path<u32>,
    Json(patch): Json<TaskPatch>,
) -> Response {
    match store.set_done(id, patch.done) {
        Some(task) => (StatusCode::OK, Json(task)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody {
                error: format!("no task with id {id}"),
            }),
        )
            .into_response(),
    }
}

async fn delete_task(State(store): State<Arc<TaskStore>>, Path(id): Path<u32>) -> StatusCode {
    if store.delete(id) {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

// ============================================================================
// Helpers — this lesson's testing toolkit
// ============================================================================

/// Fire ONE request at a router and read the response. This is the
/// whole trick behind the guided tour: a Router is a tower Service, so
/// `oneshot` (tower's ServiceExt) drives it directly — no TCP involved.
/// Real servers differ only in that their requests arrive from a socket.
async fn hit(app: Router, method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        // axum's Json extractor REQUIRES this header — without it the
        // request is rejected with 415 before the handler runs (see
        // exercise 7 in the README).
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let request = builder
        .body(Body::from(body.unwrap_or_default().to_owned()))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// Fire a request AND print it as one line: `GET /tasks -> 200 OK []`.
/// The capstone's scripted session is just a sequence of these.
async fn show(app: Router, method: Method, uri: &str, body: Option<&str>) {
    let (status, text) = hit(app, method.clone(), uri, body).await;
    let body = if text.is_empty() { "(no body)" } else { &text };
    println!(
        "  {:<7} {:<22} -> {} {}",
        method.as_str(),
        uri,
        status,
        body
    );
}
