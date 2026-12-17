---
id: axum-servers-routing-and-handlers
title: Axum Servers, Routing, Handlers & Oneshot Testing
shortDescription: Axum 0.8 `Router`, `{param}` & `{*rest}` routes, `MethodRouter`, `.nest`/`.merge`, `IntoResponse`, and `tower::ServiceExt::oneshot` testing.
category: rust-backend-development
difficulty: intermediate
tags:
  - axum
  - router
  - handlers
  - IntoResponse
  - tower
  - oneshot
aliases:
  - how do I create an Axum handler
  - Axum router
  - Axum 0.8
prerequisites:
  - async-concurrency-and-arc-mutex
  - serde-serialization-and-json
related:
  - axum-middleware-and-extractors
  - postgresql-and-sqlx-crud
projects:
  - 16_your_first_axum_server
  - 18_routing_and_handlers
lastUpdated: "2026-12-17"
officialDocs:
  - title: Axum Documentation - Router & Handlers
    url: https://docs.rs/axum/latest/axum/
  - title: Tower ServiceExt::oneshot
    url: https://docs.rs/tower/latest/tower/trait.ServiceExt.html
---

## 1. What Is It?

**Quick Explanation:** `axum::Router` maps HTTP paths and methods to `async fn` handlers built on top of Tower's `Service` trait. Handlers declare inputs via extractors (`State`, `Path`, `Query`, `Json`) and return any type implementing `IntoResponse` (`Json<T>`, `(StatusCode, Json<T>)`, `Result<T, AppError>`).

**Deep Dive:** In Axum 0.8, path parameters use `{id}` and tail wildcards use `{*rest}`. Routers are generic over their state type (`Router<AppState>`) and convert to `Router<()>` once `.with_state(state)` is called. Because `Router` implements `tower::Service`, you can test every route, extractor, middleware, and error response in-process using `app.oneshot(request).await` without opening a TCP port.

## 2. Why Does Rust Provide It?

Axum avoids heavy custom macros or runtime reflection: handler signatures are type-checked at compile time, extractors compose cleanly, and Tower middleware works uniformly across HTTP services.

## 3. When Should I Use It?

- REST/JSON APIs, internal microservices, webhooks, OpenAPI-documented HTTP backends.
- `.nest("/api/v1", api)` for prefixing route groups; `.merge(other_router)` for combining independent modules (such as `SwaggerUi`).
- `tower::ServiceExt::oneshot` inside `#[tokio::test]` integration suites.

## 4. When Should I Avoid It?

- Avoid returning bare `StatusCode` on some error paths and `Json(ErrorBody)` on others (seen in Lesson 16/18 `delete` handlers)—standardize on `Result<T, AppError>`.

## 5. Basic Syntax

```rust
use axum::{extract::{Path, State}, http::StatusCode, routing::get, Json, Router};

let app = Router::new()
    .route("/tasks", get(list_tasks).post(create_task))
    .route("/tasks/{id}", get(get_task).delete(delete_task))
    .with_state(store);
```

## 6. Detailed Syntax

- **Route syntax (Axum 0.8):** `/users/{id}`, `/files/{*key}` (matches multi-segment keys).
- **Method chaining:** `.route("/items", get(list).post(create).on(MethodFilter::PUT | MethodFilter::PATCH, upsert))`.
- **Custom `IntoResponse`:** Implement `IntoResponse` on wrapper types (`Html(String)`) or error enums (`AppError`).

## 7. Practical Examples

### [Repository Excerpt] Mixed-Outcome Handler & `oneshot` Test Helper (`lessons/16_your_first_axum_server/src/main.rs#L600-L611, L646-L664`)

```rust
async fn get_task(State(store): State<Arc<TaskStore>>, Path(id): Path<u32>) -> Response {
    match store.get(id) {
        Some(task) => (StatusCode::OK, Json(task)).into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorBody { error: format!("no task with id {id}") }),
        )
            .into_response(),
    }
}

async fn hit(app: Router, method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(header::CONTENT_TYPE, "application/json");
    }
    let request = builder.body(Body::from(body.unwrap_or_default().to_owned())).unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}
```

## 8. Line-by-Line Explanation

1. `(StatusCode::NOT_FOUND, Json(ErrorBody { ... })).into_response()` — Combines HTTP status code and JSON body into a single `Response` type so both `match` arms return the same type.
2. `app.oneshot(request).await` — Consumes a cloned `Router` to dispatch one HTTP request through routing, extractors, and middleware in memory.

## 9. Common Mistakes

- **Axum 0.7 `:id` syntax:** Axum 0.8 panics at startup on `/:id`—always use `/{id}` and `/{*rest}`.
- **Body extractor ordering:** Placing `Json<T>` before `State<S>` or `Path<T>` fails `Handler` trait bounds.
- **Unclamped pagination (`18_routing_and_handlers/src/main.rs:806`):** `page.saturating_sub(1) * per_page` can overflow `u32` on hostile query inputs; use `per_page.clamp(1, 100)` and `checked_mul` / `usize` arithmetic.

## 10. Compiler Errors and Solutions

- **`E0277: ...: Handler<_, _> is not satisfied`**: Enable `axum = { version = "0.8", features = ["macros"] }` and annotate `#[axum::debug_handler]` to see the exact parameter or `Send` error.
- **`E0599: no method named oneshot found`**: Add `use tower::ServiceExt;`.

## 11. Best Practices

- Return `Result<Json<T>, AppError>` (or `Result<(StatusCode, Json<T>), AppError>`) consistently from handlers.
- Add `.fallback(not_found_json)` so unknown routes return structured JSON 404s instead of empty bodies.
- Wire graceful shutdown via `axum::serve(listener, app).with_graceful_shutdown(...)`.

## 12. Performance Considerations

- `Router` clones cheaply per connection; avoid putting large un-`Arc`ed buffers directly in `AppState`.
- Streaming responses (`Body::from_stream`) avoid buffering large payloads in RAM.

## 13. Security Considerations

- Axum defaults to a 2 MiB body limit (`DefaultBodyLimit`); raise or lower explicitly per upload route.
- Configure CORS, request timeouts, and tracing layers in production servers.

## 14. Production-Quality Usage

- **Beginner-friendly:** Single-file `Router` returning `String` or `Response`.
- **Idiomatic:** Nested `/api/v1` `Router` + `FromRef` + `Result<Json<T>, AppError>` + `oneshot` tests.
- **Production-ready:** `#[axum::debug_handler]` in dev, uniform JSON `AppError`, clamped pagination, `TraceLayer` + timeouts + graceful shutdown.

## 15. Related Topics

- [Axum Middleware & Extractors](/topics/axum-middleware-and-extractors)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)
- [OpenAPI & Swagger (utoipa)](/topics/openapi-and-swagger-utoipa)

## 16. Official Rust Documentation

- [Axum Crate Docs](https://docs.rs/axum/latest/axum/)
- [Axum Examples Repository](https://github.com/tokio-rs/axum/tree/main/examples)
