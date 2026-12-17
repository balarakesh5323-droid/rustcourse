// ============================================================================
// Lesson 23 — OpenAPI + Swagger: API docs that can't drift from the code
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p openapi_swagger             # the guided tour
//     cargo run -p openapi_swagger -- --serve  # the real server
//
// NO containers needed — the store is in-memory (docs are the subject,
// storage is not), and Swagger UI is VENDORED into the binary (utoipa-
// swagger-ui's `vendored` feature): no CDN, no network, works offline.
// Serve mode listens on http://127.0.0.1:3006 — open /swagger-ui.
//
// Concepts:
//   - utoipa 6: the types handlers ALREADY use derive the OpenAPI 3.1
//     document — #[derive(ToSchema)] for bodies, #[utoipa::path] for
//     operations, #[derive(OpenApi)] for the registry
//   - doc comments become the docs: first line = summary, rest =
//     description; field comments become property descriptions
//   - $refs auto-collected into components.schemas; info.title/version
//     come from Cargo.toml — zero duplication, zero drift
//   - utoipa-swagger-ui: the interactive explorer merged into the same
//     router (one port, one process, one deploy unit)
//   - the two ways generated docs STILL rot — spec<->router drift and
//     dangling $refs — and the runtime checks that catch both
//
// Lessons 18-22 shipped five APIs whose contract lived in README
// tables and memory. This lesson makes the contract CODE: change a
// type and the spec changes with it; and the tour proves the promise
// by demanding every status the spec documents.
// ============================================================================

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Query, Request, State},
    http::{Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use utoipa::{Modify, OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19/20/21/22)

// ============================================================================
// The domain types — these ARE the schemas
// ============================================================================

/// An article as the API returns it.
///
/// The doc comments are not decoration: utoipa copies them into the
/// generated spec (section 1). One type, two jobs — serde serializes
/// it, ToSchema DESCRIBES it. Same definition, no drift possible.
#[derive(Serialize, ToSchema, Clone)]
struct Article {
    /// Server-assigned id.
    id: i64,
    /// Human title; the handler enforces 1..=100 chars.
    title: String,
    /// The article body.
    body: String,
    /// Free-form tags; GET /articles?tag=... filters on them.
    tags: Vec<String>,
}

/// What POST /articles accepts.
///
/// Note what's MISSING vs Article: no id — the server owns it. The
/// shape difference is exactly what the spec must communicate, and
/// two types keep "what you send" and "what you get" honest.
#[derive(Deserialize, ToSchema)]
struct NewArticle {
    /// Human title; the handler enforces 1..=100 chars.
    title: String,
    /// The article body.
    body: String,
    /// Free-form tags.
    tags: Vec<String>,
}

/// The error shape — one documented body for every failure path, so
/// every 4xx in the spec points at the same $ref.
#[derive(Serialize, ToSchema)]
struct Error {
    /// What went wrong, in one sentence.
    error: String,
}

/// The optional `?tag=` query param for GET /articles.
#[derive(Deserialize)]
struct TagFilter {
    tag: Option<String>,
}

// ============================================================================
// The store — in-memory on purpose
// ============================================================================

/// The store: Lesson 18's `Arc<Mutex<T>>` in-memory pattern. Deliberately
/// NOT Postgres — this lesson's subject is the DOCUMENT, and a lesson
/// that needs containers to demo docs points the wrong way. Both modes
/// start from the same two seeded articles, so every run is identical.
#[derive(Clone)]
struct AppState {
    store: Arc<Mutex<Store>>,
}

struct Store {
    articles: Vec<Article>,
    next_id: i64,
}

impl AppState {
    fn seeded() -> Self {
        Self {
            store: Arc::new(Mutex::new(Store {
                articles: vec![
                    Article {
                        id: 1,
                        title: "Lessons in Rust".to_string(),
                        body: "Two decades of Rust lessons, in one repo.".to_string(),
                        tags: vec!["rust".to_string(), "openapi".to_string()],
                    },
                    Article {
                        id: 2,
                        title: "Async axum".to_string(),
                        body: "Tokio, futures, and one handler at a time.".to_string(),
                        tags: vec!["async".to_string()],
                    },
                ],
                next_id: 3,
            })),
        }
    }
}

/// The route table in ONE place: `build_app` registers exactly these,
/// and the drift check (section 4) compares the generated spec against
/// exactly this list. Routes and docs are built by TWO different macros
/// and nothing in the type system couples them — this constant plus the
/// check are the bridge. (Keeping it honest is exercise 9's job.)
const ROUTES: [(&str, &str); 4] = [
    ("GET", "/articles"),
    ("POST", "/articles"),
    ("GET", "/articles/{id}"),
    ("DELETE", "/articles/{id}"),
];

// ============================================================================
// The document registry
// ============================================================================

/// `#[derive(OpenApi)]` assembles everything into the document:
///
///   paths(...)      the handlers whose #[utoipa::path] attributes
///                   become the spec's operations — every type they
///                   mention is auto-collected into components.schemas
///   info(...)       MERGES over defaults: title + version come from
///                   Cargo.toml (openapi_swagger / 0.1.0), so there is
///                   nothing to keep in sync here
///   tags(...)       grouping labels for the UI
///   servers(...)    where the API lives, as the spec says it
#[derive(OpenApi)]
#[openapi(
    paths(list_articles, get_article, create_article, delete_article),
    info(description = "A compact articles API — the vehicle for this lesson's docs. The store is in-memory: no containers needed."),
    tags((name = "articles", description = "Everything this API says about articles")),
    servers((url = "http://127.0.0.1:3006", description = "local dev")),
    // (exercise 6) uncomment and run — section 4's $ref check panics:
    // modifiers(&GhostRef),
)]
struct ApiDoc;

// ============================================================================
// main — the tour, or the real server
// ============================================================================

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    let state = AppState::seeded();
    let app = build_app(state);

    // The generated document, as JSON — every section below reads from
    // this one Value, because the tour checks what the SERVE mode serves.
    let spec = serde_json::to_value(ApiDoc::openapi()).expect("spec serializes");

    schemas_are_docs(&spec);
    paths_describe_endpoints(&spec);
    the_generated_document(&spec);
    trust_but_verify(&spec);
    swagger_ui_offline(app.clone()).await;
    the_live_api(app.clone()).await;
    capstone();

    println!("That's the contract loop: types -> spec -> UI, with the tour demanding");
    println!("every promise the spec makes. Open the explorer:");
    println!("    cargo run -p openapi_swagger -- --serve   then  http://127.0.0.1:3006/swagger-ui");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// SERVE MODE — `cargo run -p openapi_swagger -- --serve`. The same
/// router as the tour, on a real socket at http://127.0.0.1:3006.
/// Ctrl-C to stop. No containers, no setup — open /swagger-ui.
async fn serve_for_real() {
    let state = AppState::seeded();
    let app = build_app(state);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3006").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3006: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (OpenAPI + Swagger) ==");
    println!();
    println!("  GET    /articles            list (?tag=...)      (200)");
    println!("  POST   /articles            create               (201 / 400)");
    println!("  GET    /articles/{{id}}       fetch                (200 / 404)");
    println!("  DELETE /articles/{{id}}       remove               (204 / 404)");
    println!();
    println!("  docs:  http://127.0.0.1:3006/swagger-ui           <- open this");
    println!("  spec:  http://127.0.0.1:3006/api-docs/openapi.json");
    println!();

    axum::serve(listener, app).await.expect("serve until Ctrl-C");
}

// ============================================================================
// Section 1 — schemas: the types ARE the documentation
// ============================================================================

/// `#[derive(ToSchema)]` turns a type into an OpenAPI component: doc
/// comments become `description`s, Rust types become OpenAPI types
/// (String -> string, i64 -> integer, Vec<T> -> array). The SAME type
/// serde serializes is the type utoipa describes — one definition, two
/// consumers. This is the whole trick: the docs are a PROJECTION of the
/// code, not a parallel artifact.
fn schemas_are_docs(spec: &Value) {
    println!("== 1. Schemas: the types ARE the documentation ==");

    let article = &spec["components"]["schemas"]["Article"];
    println!("  components.schemas.Article (generated — nobody hand-wrote this):");
    for line in serde_json::to_string_pretty(article).expect("component serializes").lines() {
        println!("    {line}");
    }
    println!();
    println!("  the struct's doc comment became `description`, the FIELD doc comments");
    println!("  became property descriptions, and the required list came from the");
    println!("  non-Option fields. Write a doc comment, get documentation.");

    let new_article = &spec["components"]["schemas"]["NewArticle"];
    println!();
    println!(
        "  NewArticle: required [{}] — NO id: the server owns it, and the",
        required_list(new_article)
    );
    println!("  spec says so. Article vs NewArticle is the point: two types keep");
    println!("  'what you send' and 'what you get' honest.");

    let error = &spec["components"]["schemas"]["Error"];
    println!();
    println!(
        "  Error is a schema too: required [{}] — every failure body in the API",
        required_list(error)
    );
    println!("  is documented as one shape, $ref'd from every 4xx (section 2).");
    println!();
}

// ============================================================================
// Section 2 — paths: each endpoint, described where it lives
// ============================================================================

/// `#[utoipa::path]` on a handler describes ONE operation: method, path,
/// params, request body, responses. The handler's doc comment becomes
/// the operation's summary (first line) + description (the rest), and
/// `operationId` defaults to the function name — the docs are written
/// where the behavior lives, so they move when the behavior moves.
fn paths_describe_endpoints(spec: &Value) {
    println!("== 2. Paths: #[utoipa::path] describes each endpoint ==");

    let list = &spec["paths"]["/articles"]["get"];
    let tag_param = &list["parameters"][0];
    println!("  GET  /articles  (handler: list_articles)");
    println!(
        "    param: {} in {} ({}) — Option<T> in the attribute means optional",
        tag_param["name"].as_str().unwrap_or("-"),
        tag_param["in"].as_str().unwrap_or("-"),
        tag_param["schema"]["type"].as_str().unwrap_or("-"),
    );
    println!(
        "    200: {} -> {}",
        list["responses"]["200"]["description"].as_str().unwrap_or("-"),
        ref_of(list["responses"]["200"]["content"]["application/json"]["schema"].clone()),
    );

    let create = &spec["paths"]["/articles"]["post"];
    println!();
    println!("  POST /articles  (handler: create_article)");
    println!("    operationId:  {}", create["operationId"].as_str().unwrap_or("-"));
    println!("    summary:      {}", create["summary"].as_str().unwrap_or("-"));
    println!(
        "    requestBody:  -> {}",
        ref_of(create["requestBody"]["content"]["application/json"]["schema"].clone()),
    );
    println!(
        "    201: {} -> {}",
        create["responses"]["201"]["description"].as_str().unwrap_or("-"),
        ref_of(create["responses"]["201"]["content"]["application/json"]["schema"].clone()),
    );
    println!(
        "    400: {} -> {}",
        create["responses"]["400"]["description"].as_str().unwrap_or("-"),
        ref_of(create["responses"]["400"]["content"]["application/json"]["schema"].clone()),
    );

    let get_one = &spec["paths"]["/articles/{id}"]["get"];
    let id_param = &get_one["parameters"][0];
    println!();
    println!("  GET  /articles/{{id}}  (handler: get_article)");
    println!(
        "    param: {} in {} ({})",
        id_param["name"].as_str().unwrap_or("-"),
        id_param["in"].as_str().unwrap_or("-"),
        id_param["schema"]["type"].as_str().unwrap_or("-"),
    );
    println!(
        "    200 -> {}   404 -> {}",
        ref_of(get_one["responses"]["200"]["content"]["application/json"]["schema"].clone()),
        ref_of(get_one["responses"]["404"]["content"]["application/json"]["schema"].clone()),
    );
    println!();
    println!("  every body above bottoms out in a $ref — utoipa auto-collected Article,");
    println!("  NewArticle and Error into components.schemas because the paths mention");
    println!("  them.");
    println!("  (section 3 prints the assembled document; section 4 checks its coherence)");
    println!();

    // (exercise 1) The type system guards the spec. In create_article's
    // #[utoipa::path], swap the 400 line for:
    //     (status = 400, description = "Validation failed", body = Untyped),
    // and build:
    // -> error[E0277]: the trait bound `Untyped: ToSchema` is not satisfied
    //    help: the trait `ToSchema` is not implemented for `Untyped`
    // utoipa can only describe types that ARE schemas (Untyped lives at
    // the bottom of this file). Comment it back.
    //
    // (exercise 2) Same spot, but a type that doesn't exist at all:
    //     (status = 400, description = "Validation failed", body = Ghost),
    // -> error[E0425]: cannot find type `Ghost` in this scope
    // A doc typo is a COMPILE error, not a runtime surprise — the macro
    // sees the attribute before anything runs. Comment it back.
    //
    // (exercise 3) The registry lists handlers by NAME. Add `undocumented`
    // (defined at the bottom — it has no #[utoipa::path] attribute) to
    // ApiDoc's paths(...) list and build:
    // -> error[E0425]: cannot find type `__path_undocumented` in this scope
    //    error[E0433]: cannot find module or crate `__path_undocumented` in this scope
    // The derive references a hidden module generated per ANNOTATED
    // handler; an unannotated one leaves nothing to point at. The fix is
    // on the function: annotate it. Comment it back.
    //
    // (exercise 4) Typo the registry attribute itself: on ApiDoc's
    // #[openapi(...)], write `pathz(list_articles, ...)` instead of
    // `paths(...)` and build:
    // -> error: unexpected attribute, expected any of: handlers, components,
    //    modifiers, security, tags, external_docs, servers, nest, version
    // The macro parser enumerates what it knows (and the list it prints
    // is slightly stale — `paths`/`info` are accepted but not listed).
    // Comment it back.
}

// ============================================================================
// Section 3 — the assembled document
// ============================================================================

/// `ApiDoc::openapi()` assembles the registry into the document. Two
/// defaults worth noticing: OpenAPI 3.1.0 (the JSON-Schema-native
/// revision — utoipa 6's output), and info.title/version read from
/// Cargo.toml at macro-expansion time, so the document's identity can't
/// drift from the package's.
fn the_generated_document(spec: &Value) {
    println!("== 3. The document: one derive, assembled from everything above ==");
    println!("  openapi: {}", spec["openapi"].as_str().expect("spec version"));
    println!(
        "  info:    title={} version={} — both from Cargo.toml, zero duplication",
        spec["info"]["title"].as_str().expect("title"),
        spec["info"]["version"].as_str().expect("version"),
    );
    println!("           description={}", spec["info"]["description"].as_str().expect("description"));
    println!(
        "  servers: {} ({})",
        spec["servers"][0]["url"].as_str().expect("server url"),
        spec["servers"][0]["description"].as_str().unwrap_or("-"),
    );
    println!("  tags:    {}", spec["tags"][0]["name"].as_str().expect("tag name"));
    let schema_keys = spec["components"]["schemas"]
        .as_object()
        .expect("components.schemas")
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    println!("  components.schemas: [{schema_keys}]");
    println!();

    // The tour asserts its own story (the house rule since Lesson 19).
    assert_eq!(spec["openapi"], json!("3.1.0"));
    assert_eq!(spec["info"]["title"], json!("openapi_swagger"));
    assert_eq!(spec["info"]["version"], json!("0.1.0"));
    assert_eq!(spec["servers"][0]["url"], json!("http://127.0.0.1:3006"));
    assert_eq!(spec["tags"][0]["name"], json!("articles"));
    assert_eq!(
        schema_keys, "Article, Error, NewArticle",
        "components.schemas should hold exactly the three documented types"
    );
    println!("  (assertions passed: version, identity, server, tag, schema set)");
    println!();
}

// ============================================================================
// Section 4 — trust, but verify: the two ways generated docs still rot
// ============================================================================

/// The compiler guarantees the TYPES compile. It does NOT guarantee the
/// DOCUMENT is coherent, and generated docs rot in exactly two ways:
///
///   DRIFT      a handler stays on the router but drops out of paths()
///              (or vice versa) — routes and docs are TWO macros, and
///              nothing couples them. The ROUTES constant + check_no_drift
///              are the bridge.
///   DANGLING   a $ref points at a schema that isn't in components —
///              the spec compiles, serves, and is broken. Check every
///              $ref resolves. (Exercise 6 proves it on purpose.)
fn trust_but_verify(spec: &Value) {
    println!("== 4. Trust, but verify: the two ways docs still rot ==");

    check_no_drift(spec);
    println!("  drift check:  all {} routes in ROUTES are documented — OK", ROUTES.len());

    let refs = check_refs_resolve(spec);
    println!("  $ref check:   {refs} references walked, every one resolves — OK");
    println!();
    println!("  both checks run on EVERY tour run — and exercise 5/6 break them");
    println!("  on purpose, because a check nobody has seen fail is a check");
    println!("  nobody believes.");
    println!();

    // (exercise 5) Spec<->router DRIFT: comment out `list_articles,` in
    // ApiDoc's paths(...) — the handler stays registered on the router,
    // but the spec loses GET /articles — and run:
    // -> panicked at ...: SPEC DRIFT: GET /articles is registered on the
    //    router but missing from the spec
    // Restore it after reading the panic.
    //
    // (exercise 6) The DANGLING $ref: uncomment `modifiers(&GhostRef),`
    // in ApiDoc's #[openapi(...)] (the Modify impl lives at the bottom)
    // and run:
    // -> panicked at ...: DANGLING $ref: #/components/schemas/Ghost —
    //    components.schemas has no such schema
    // The spec COMPILES and the server serves it — Swagger UI would
    // render broken pages. Coherence is a runtime property: check it.
    // Comment it back.
}

/// Check every route in ROUTES appears in the spec, with its method.
fn check_no_drift(spec: &Value) {
    let paths = spec["paths"].as_object().expect("spec has a paths object");
    for (method, path) in ROUTES {
        let Some(item) = paths.get(path) else {
            panic!("SPEC DRIFT: {method} {path} is registered on the router but missing from the spec");
        };
        assert!(
            item.get(method.to_ascii_lowercase().as_str()).is_some(),
            "SPEC DRIFT: {method} {path} is registered on the router but missing from the spec"
        );
    }
}

/// Walk the whole spec and verify every $ref resolves. Returns how many
/// references were checked. (Refs in this spec all look like
/// "#/components/schemas/Article" — so the check is: does the name
/// exist in components.schemas?)
fn check_refs_resolve(spec: &Value) -> usize {
    let schemas = spec["components"]["schemas"]
        .as_object()
        .expect("spec has components.schemas");
    let mut dangling = Vec::new();
    let mut checked = 0usize;
    walk_for_refs(spec, &mut |reference| {
        checked += 1;
        let name = reference.rsplit('/').next().unwrap_or_default();
        if !schemas.contains_key(name) {
            dangling.push(reference.to_string());
        }
    });
    dangling.sort();
    dangling.dedup();
    assert!(
        dangling.is_empty(),
        "DANGLING $ref: {} — components.schemas has no such schema",
        dangling.join(", ")
    );
    checked
}

/// Recursive walk: every "$ref" key in the JSON tree gets visited.
fn walk_for_refs(value: &Value, visit: &mut impl FnMut(&str)) {
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                if key == "$ref" {
                    if let Some(reference) = value.as_str() {
                        visit(reference);
                    }
                } else {
                    walk_for_refs(value, visit);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                walk_for_refs(item, visit);
            }
        }
        _ => {}
    }
}

// ============================================================================
// Section 5 — Swagger UI: merged in, and fully offline
// ============================================================================

/// `SwaggerUi::new("/swagger-ui").url(...)` converted into a Router and
/// MERGED into the API's own router: one port, one process, one deploy
/// unit. The `vendored` feature embeds the Swagger UI dist in the
/// binary — no CDN fetch at build time, no outbound call at run time.
/// The UI's own tests (upstream) pin the exact statuses asserted below.
async fn swagger_ui_offline(app: Router) {
    println!("== 5. Swagger UI: the explorer, merged in and fully offline ==");

    let (status, _) = hit(app.clone(), &Method::GET, "/swagger-ui", &[], Vec::new()).await;
    println!("  GET /swagger-ui             -> {status} (redirect to the slash form)");
    assert_eq!(status, StatusCode::SEE_OTHER);

    let (status, _) = hit(app.clone(), &Method::GET, "/swagger-ui/", &[], Vec::new()).await;
    println!("  GET /swagger-ui/            -> {status} (the explorer — open it in a browser)");
    assert_eq!(status, StatusCode::OK);

    let (status, _) = hit(app.clone(), &Method::GET, "/swagger-ui/swagger-ui.css", &[], Vec::new()).await;
    println!("  GET /swagger-ui/swagger-ui.css -> {status} (a VENDORED asset — nothing left the process)");
    assert_eq!(status, StatusCode::OK);

    let (status, text) = hit(app.clone(), &Method::GET, "/api-docs/openapi.json", &[], Vec::new()).await;
    println!("  GET /api-docs/openapi.json  -> {status} (the spec the UI consumes)");
    assert_eq!(status, StatusCode::OK);
    let served: Value = serde_json::from_str(&text).expect("the served spec is JSON");
    assert_eq!(served["openapi"], json!("3.1.0"));
    println!();
    println!("  vendored = the UI ships INSIDE the .exe: no CDN, no outbound calls,");
    println!("  works on a plane. The .url() path is yours to choose — the UI is");
    println!("  configured with whatever urls you register (multiple APIs, one UI).");
    println!();
}

// ============================================================================
// Section 6 — the live API: every promised status, demanded
// ============================================================================

/// The contract loop closes here: the types generated the spec (s1-s3),
/// the spec documents these endpoints, and now the tour DEMANDS every
/// status the spec promises — same oneshot harness as Lessons 19-22,
/// same rule since Lesson 19: the tour asserts its own story. This is
/// the exact router serve mode puts on :3006.
async fn the_live_api(app: Router) {
    println!("== 6. The live API: every promised status, demanded ==");

    let (status, body) = show(app.clone(), Method::GET, "/articles", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    let count = body.as_array().map_or(0, Vec::len);
    assert_eq!(count, 2);
    println!("  seeded: {count} articles, ids 1-2");

    let (status, body) = show(app.clone(), Method::GET, "/articles?tag=ghost", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    let leaked = body.as_array().map_or(usize::MAX, Vec::len);
    assert_eq!(leaked, 0, "TAG FILTER LEAKED: expected 0 articles for tag=ghost, got {leaked}");
    println!("  no matches is DATA, not a leak: ?tag=ghost answered 200 with []");

    let (status, body) = show(app.clone(), Method::GET, "/articles?tag=rust", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 1);
    assert_eq!(body[0]["title"], json!("Lessons in Rust"));
    println!("  the ?tag=rust filter narrowed 2 -> 1, as the spec's param promises");
    // (exercise 8) Break the filter: in list_articles, replace the filter
    // closure with `.filter(|_| true)` (match everything) and run — the
    // ?tag=ghost probe above gets 2 articles and panics:
    // -> panicked at ...: assertion `left == right` failed: TAG FILTER
    //    LEAKED: expected 0 articles for tag=ghost, got 2
    // The spec documents ?tag=...; the tour proves it filters. Restore it.

    let (status, body) = show(app.clone(), Method::GET, "/articles/1", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], json!("Lessons in Rust"));

    let (status, body) = show(app.clone(), Method::GET, "/articles/999", &[], Vec::new()).await;
    // 404 {"error":"article not found"} — the documented Error shape
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "article not found"}));

    // 201 + a Location header — the spec documents the 201; this asserts
    // the header its readers care about. (One request reads the headers
    // directly; hit()/show() above return status+body only.)
    let request = Request::builder()
        .method(Method::POST)
        .uri("/articles")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"title": "Third wheel", "body": "the new kid on the block", "tags": ["smoke"]})
                .to_string(),
        ))
        .expect("request builds");
    let response = app.clone().oneshot(request).await.expect("oneshot");
    let created_status = response.status();
    let location = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("(none)")
        .to_string();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body reads");
    let created: Value = serde_json::from_slice(&bytes).expect("created article is JSON");
    println!(
        "  POST   /articles           -> {created_status} location={location} id={}",
        created["id"]
    );
    assert_eq!(created_status, StatusCode::CREATED);
    assert_eq!(location, "/articles/3");
    assert_eq!(created["id"], json!(3));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[],
        json_body(json!({"title": "", "body": "x", "tags": []})),
    )
    .await;
    // 400 {"error":"title must not be empty"} — a DOCUMENTED failure,
    // not a surprise: the spec's 400 response is exactly this.
    assert_eq!(status, StatusCode::BAD_REQUEST); // (exercise 7)
    assert_eq!(body, json!({"error": "title must not be empty"}));
    // (exercise 7) Disable the validation: in create_article, comment out
    // the `if body.title.trim().is_empty()` block and run — the empty-title
    // POST above gets 201 instead of 400, and the assertion panics:
    // -> assertion `left == right` failed
    //      left: 201
    //     right: 400        (StatusCode's Debug is the bare code)
    // The tour demands every status the spec promises. Restore it.

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[],
        json_body(json!({"title": "x".repeat(101), "body": "x", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({"error": "title must be 100 characters or fewer"}));
    println!("  (the 101-char title got the second documented 400 — the spec's");
    println!("   Article doc comment says 1..=100, the handler agrees)");

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/3", &[], Vec::new()).await;
    println!("  DELETE /articles/3          -> {status} (no body — 204)");
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = hit(app.clone(), &Method::GET, "/articles/3", &[], Vec::new()).await;
    println!("  GET    /articles/3          -> {status} (gone — the documented 404)");
    assert_eq!(status, StatusCode::NOT_FOUND);
    println!();
}

// ============================================================================
// Section 7 — capstone: where every piece lives
// ============================================================================

/// No requests here — sections 5-6 already ran them. This is the map:
/// one type, one attribute, one registration, one check, and the
/// document assembles itself.
fn capstone() {
    println!("== 7. Capstone: where every piece lives ==");
    println!("  GET    /articles            list (?tag=...)   -> 200 [Article]");
    println!("  POST   /articles            create            -> 201 Article + Location / 400 Error");
    println!("  GET    /articles/{{id}}       fetch             -> 200 Article / 404 Error");
    println!("  DELETE /articles/{{id}}       remove            -> 204 / 404 Error");
    println!();
    println!("  docs:  /swagger-ui              the explorer (vendored, offline)");
    println!("         /api-docs/openapi.json   the spec itself");
    println!();
    println!("  The contract is now CODE: change a type, the spec changes with it;");
    println!("  drop a handler from paths(), section 4's drift check fails the run.");
    println!("  That is the difference between docs that describe the API and");
    println!("  docs that ARE the API's description.");
    println!();
    println!("  the same router, on a real socket: cargo run -p openapi_swagger -- --serve");
    println!();
}

// ============================================================================
// The API — router, handlers, error shape
// ============================================================================

/// Build the router — one place, both modes (tour oneshots + serve).
/// Note the asymmetry this lesson lives on: routes are registered HERE,
/// documented in #[utoipa::path] attributes THERE. Two macros, no
/// compiler coupling — section 4's checks are the bridge, and the
/// SwaggerUi merge rides the same router (one port, one deploy unit).
fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/articles", get(list_articles).post(create_article))
        .route("/articles/{id}", get(get_article).delete(delete_article))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .with_state(state)
}

/// GET /articles — list, optionally filtered by tag.
///
/// The `tag` query param narrows the list to articles carrying that tag;
/// no param, no filter. 200 with a (possibly empty) array — never 404:
/// "no matches" is data, not a missing resource.
#[utoipa::path(
    get,
    path = "/articles",
    tag = "articles",
    params(("tag" = Option<String>, Query, description = "Only articles carrying this tag")),
    responses(
        (status = 200, description = "Matching articles, possibly empty", body = [Article]),
    ),
)]
async fn list_articles(State(state): State<AppState>, Query(filter): Query<TagFilter>) -> Json<Vec<Article>> {
    let store = state.store.lock().expect("store lock");
    let matching = store
        .articles
        .iter()
        .filter(|article| {
            filter
                .tag
                .as_deref()
                .is_none_or(|tag| article.tags.iter().any(|article_tag| article_tag == tag))
        })
        .cloned()
        .collect();
    Json(matching)
}

/// GET /articles/{id} — fetch one article.
///
/// 404 carries the documented Error shape — the same body every other
/// failure in the API uses.
#[utoipa::path(
    get,
    path = "/articles/{id}",
    tag = "articles",
    params(("id" = i64, Path, description = "Article id")),
    responses(
        (status = 200, description = "The article", body = Article),
        (status = 404, description = "No article with that id", body = Error),
    ),
)]
async fn get_article(State(state): State<AppState>, Path(id): Path<i64>) -> Response {
    let store = state.store.lock().expect("store lock");
    match store.articles.iter().find(|article| article.id == id) {
        Some(article) => Json(article.clone()).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// POST /articles — create one.
///
/// 201 + Location on success; the two validation failures are DOCUMENTED
/// responses (400 + Error), not surprises. Validation runs before the
/// store is touched: a rejected write changes nothing.
#[utoipa::path(
    post,
    path = "/articles",
    tag = "articles",
    request_body = NewArticle,
    responses(
        (status = 201, description = "Article created", body = Article),
        (status = 400, description = "Validation failed", body = Error),
    ),
)]
async fn create_article(State(state): State<AppState>, Json(body): Json<NewArticle>) -> Response {
    // (exercise 7) the check below is what the tour's 400 asserts —
    // comment it out and watch section 6 panic
    if body.title.trim().is_empty() {
        return error_response(StatusCode::BAD_REQUEST, "title must not be empty");
    }
    if body.title.chars().count() > 100 {
        return error_response(StatusCode::BAD_REQUEST, "title must be 100 characters or fewer");
    }

    let mut store = state.store.lock().expect("store lock");
    let id = store.next_id;
    store.next_id += 1;
    let article = Article {
        id,
        title: body.title,
        body: body.body,
        tags: body.tags,
    };
    store.articles.push(article.clone());

    let location = format!("/articles/{id}");
    (
        StatusCode::CREATED,
        [(header::LOCATION, location.as_str())],
        Json(article),
    )
        .into_response()
}

/// DELETE /articles/{id} — remove one.
///
/// 204 with NO body on success (the spec documents that — "no content"
/// is a statement, not an accident); 404 + Error when it's already gone.
#[utoipa::path(
    delete,
    path = "/articles/{id}",
    tag = "articles",
    params(("id" = i64, Path, description = "Article id")),
    responses(
        (status = 204, description = "Article deleted"),
        (status = 404, description = "No article with that id", body = Error),
    ),
)]
async fn delete_article(State(state): State<AppState>, Path(id): Path<i64>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    match store.articles.iter().position(|article| article.id == id) {
        Some(position) => {
            store.articles.remove(position);
            StatusCode::NO_CONTENT.into_response()
        }
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// The error body, built in one place (Lesson 22's helper, minus the
/// String-vs-static wrinkle — a JSON body owns its strings).
fn error_response(status: StatusCode, error: &str) -> Response {
    (status, Json(Error { error: error.to_string() })).into_response()
}

// ============================================================================
// Exercise machinery — inert until an exercise wakes it
// ============================================================================

/// (exercise 1) Serializes fine, but is NOT a schema. Reference it in a
/// #[utoipa::path] and the compiler stops you: utoipa can only describe
/// types that derive ToSchema.
#[allow(dead_code)]
#[derive(Serialize)]
struct Untyped {
    note: String,
}

/// (exercise 3) A handler with NO #[utoipa::path] attribute. Register it
/// in ApiDoc's paths(...) anyway and the derive reaches for a hidden
/// module that was never generated — see the exercise for the error.
#[allow(dead_code)]
async fn undocumented() -> String {
    "no #[utoipa::path] attribute here".to_string()
}

/// (exercise 6) A `Modify` that points a component at a schema that
/// DOESN'T exist — replacing Article's entry with a $ref to Ghost.
/// Enable it by uncommenting `modifiers(&GhostRef),` in ApiDoc's
/// #[openapi(...)]: the spec still compiles, still serves — and section
/// 4's $ref check panics on the dangling reference.
#[allow(dead_code)]
struct GhostRef;

impl Modify for GhostRef {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.schemas.insert(
                "Article".to_string(),
                utoipa::openapi::RefOr::Ref(utoipa::openapi::Ref::new("#/components/schemas/Ghost")),
            );
        }
    }
}

// ============================================================================
// Helpers — the testing harness (Lessons 18/19/20/21/22's pattern)
// ============================================================================

/// Fire ONE request at a router and read the response (tower::ServiceExt
/// oneshot — no TCP needed).
async fn hit(app: Router, method: &Method, uri: &str, headers: &[(&str, &str)], body: Vec<u8>) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method.clone()).uri(uri);
    if !body.is_empty() {
        // the Json extractor demands this header (axum: 415 without it)
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = app.oneshot(builder.body(Body::from(body)).unwrap()).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// Fire a request AND print it as one line. Returns (status, parsed JSON
/// — Null if none) so the tour can pull values out of responses.
async fn show(app: Router, method: Method, uri: &str, headers: &[(&str, &str)], body: Vec<u8>) -> (StatusCode, Value) {
    let (status, text) = hit(app, &method, uri, headers, body).await;
    let parsed = serde_json::from_str(&text).unwrap_or(Value::Null);
    let shown = if text.is_empty() {
        "(no body)".to_string()
    } else if text.chars().count() > 96 {
        let head: String = text.chars().take(96).collect();
        format!("{head}...")
    } else {
        text
    };
    println!(
        "  {:<6} {:<19} -> {} {}",
        method.as_str(),
        uri,
        status,
        shown
    );
    (status, parsed)
}

fn json_body(value: Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// The comma-joined required fields of a schema component.
fn required_list(schema: &Value) -> String {
    schema["required"]
        .as_array()
        .map(|array| array.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
        .unwrap_or_default()
}

/// "#/components/schemas/Article" as a short string — or "array of ..."
/// when the schema is an array whose items are refs (the tour only ever
/// prints refs; "-" means the shape drifted and deserves a look).
fn ref_of(schema: Value) -> String {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        return reference.to_string();
    }
    if let Some(reference) = schema["items"]["$ref"].as_str() {
        return format!("array of {reference}");
    }
    "-".to_string()
}