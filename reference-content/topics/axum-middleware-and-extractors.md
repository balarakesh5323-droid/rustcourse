---
id: axum-middleware-and-extractors
title: Axum Middleware, Custom Extractors & FromRef State
shortDescription: "`from_fn_with_state`, `layer` vs `route_layer`, `Extension<T>`, `FromRef` substate extraction, and `FromRequestParts` auth extractors."
category: rust-backend-development
difficulty: intermediate
tags:
  - axum
  - middleware
  - extractors
  - FromRef
  - FromRequestParts
  - Extension
aliases:
  - how do I create middleware
  - Axum extractors
  - FromRequestParts
prerequisites:
  - axum-servers-routing-and-handlers
  - traits-and-generics
related:
  - jwt-authentication-and-argon2
  - redis-rate-limiting-and-lua
projects:
  - 18_routing_and_handlers
  - 21_rate_limiting_redis
  - 22_jwt_auth
lastUpdated: "2026-12-17"
officialDocs:
  - title: Axum Extractors
    url: https://docs.rs/axum/latest/axum/extract/index.html
  - title: Axum Middleware
    url: https://docs.rs/axum/latest/axum/middleware/index.html
---

## 1. What Is It?

**Quick Explanation:** Extractors parse incoming request data declaratively via `FromRequestParts` (headers, path, query, state) or `FromRequest` (body). Middleware wraps handlers using `middleware::from_fn_with_state`, inspecting/mutating requests via `Request` and `Next`, and passing per-request data downstream through `Extension<T>`.

**Deep Dive:** Axum distinguishes two middleware attachment methods: `.layer(...)` wraps the entire router (including `.fallback` and later routes), while `.route_layer(...)` wraps *only routes already registered above it*—crucial for keeping `/health` exempt from rate limiting (Lesson 21) and keeping 404 fallbacks from returning 401 (Lesson 18). Meanwhile, implementing `FromRef<AppState>` lets handlers extract focused substates (`State<PgPool>`, `State<PostStore>`) without coupling to every field in `AppState`.

## 2. Why Does Rust Provide It?

Composability without boilerplate: auth checks (`CurrentUser`), rate limits, and request correlation IDs run orthogonally to business handlers while remaining statically typed.

## 3. When Should I Use It?

- **`FromRequestParts` (`CurrentUser`):** Route-level authentication where handlers explicitly declare `user: CurrentUser` in their signature.
- **`from_fn_with_state` + `route_layer`:** Cross-cutting concerns (request IDs, rate limiting, logging, admin-group checks) applied across groups of routes.
- **`FromRef`:** Extracting `PgPool`, `ConnectionManager`, or `PostStore` independently from `AppState`.

## 4. When Should I Avoid It?

- Avoid passing critical security invariants via unverified `Extension<T>` unless the middleware guaranteeing it runs unconditionally on those routes (otherwise missing extensions cause runtime 500s—use a `FromRequestParts` extractor like `CurrentUser` instead!).

## 5. Basic Syntax

```rust
async fn require_admin(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    match authenticate(&state, &parts.headers) {
        Ok(claims) if claims.role == "admin" => next.run(Request::from_parts(parts, body)).await,
        Ok(_) => (StatusCode::FORBIDDEN, "admin only").into_response(),
        Err(_) => (StatusCode::UNAUTHORIZED, "auth required").into_response(),
    }
}
```

## 6. Detailed Syntax

- **Extractor ordering rule:** Multiple `FromRequestParts` extractors (`State`, `Path`, `Query`, `HeaderMap`, `Extension`, `CurrentUser`) can appear in any order, followed by at most **one** body-consuming `FromRequest` extractor (`Json`, `Multipart`, `String`, `Bytes`) at the very end.
- **Axum 0.8 `FromRequestParts`:** Uses native async methods in traits (`async fn from_request_parts(...) -> Result<Self, Self::Rejection>`) with no `#[async_trait]` macro required.

## 7. Practical Examples

### [Repository Excerpt] `FromRef` Substate & `RequestId` Middleware (`lessons/18_routing_and_handlers/src/main.rs#L686-L690, L1024-L1040`)

```rust
impl FromRef<AppState> for PostStore {
    fn from_ref(state: &AppState) -> Self {
        state.posts.clone()
    }
}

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
        response.headers_mut().insert(REQUEST_ID_HEADER.clone(), value);
    }
    response
}
```

### [Repository Excerpt] `CurrentUser` Custom Extractor (`lessons/22_jwt_auth/src/main.rs#L1377-L1392`)

```rust
struct CurrentUser {
    claims: Claims,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AuthFailed;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        Ok(CurrentUser {
            claims: authenticate(state, &parts.headers)?,
        })
    }
}
```

## 8. Line-by-Line Explanation

1. `impl FromRef<AppState> for PostStore` — Allows handlers in `Router<AppState>` to declare `State(posts): State<PostStore>`.
2. `req.extensions_mut().insert(id.clone())` — Attaches `RequestId` so downstream handlers can read `Extension(id): Extension<RequestId>`.
3. `from_request_parts` — Runs before the handler body is parsed; returning `Err(AuthFailed)` short-circuits immediately with `401`.

## 9. Common Mistakes

- **Misunderstanding `NestedPath` (`18_routing_and_handlers/src/main.rs:287-288`):** `NestedPath` provides the matched mount prefix (`"/api/v1"`), not a `Vec` of tail segments (use `Path<String>` on `/{*rest}` for tail segments).
- **`route_layer` ordering:** Putting `.route("/health", ...)` *before* `.route_layer(rate_limit)` unintentionally rate-limits health checks; register exempt routes *after* `.route_layer(...)` (as Lesson 21 does at `L883-885`).
- **Using `from_fn_with_state` when no state is needed (`18_routing_and_handlers/src/main.rs:470`):** Use plain `middleware::from_fn` if the middleware has no `State` parameter.

## 10. Compiler Errors and Solutions

- **`E0277: Json<T> does not implement FromRequestParts`**: Move `Json<T>` to the last parameter of the handler.
- **`E0277: State<Sub> cannot be extracted from AppState`**: Derive `#[derive(Clone, FromRef)]` on `AppState` (requires `axum/macros`) or implement `FromRef<AppState> for Sub` manually.

## 11. Best Practices

- Prefer `FromRequestParts` extractors (`CurrentUser`) over `Extension<User>` for required auth identities—compile-time impossible to forget!
- Use `.route_layer` for auth/rate limits and `.layer` for universal instrumentation (`TraceLayer`, `request_id`).

## 12. Performance Considerations

- `FromRef` clones lightweight handles (`Arc`, `PgPool`, `ConnectionManager`); keep `AppState` free of heavy non-`Arc` fields.
- Use `Ordering::Relaxed` for non-synchronizing counters like request IDs.

## 13. Security Considerations

- Reconstruct `Request::from_parts(parts, body)` carefully when inspecting headers in middleware, and return uniform 401 vs 403 responses without leaking auth internals.

## 14. Production-Quality Usage

- **Beginner-friendly:** Parsing headers manually inside every handler (`authenticate(&store, &headers)?`).
- **Idiomatic:** `CurrentUser` (`FromRequestParts`) + `FromRef` substates + `route_layer` middleware.
- **Production-ready:** `CurrentUser` extractor + `tower_http::trace::TraceLayer` + `RequestId` + `route_layer` rate limiting with `/health` registered outside the protected layer.

## 15. Related Topics

- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)
- [JWT Authentication & Argon2id](/topics/jwt-authentication-and-argon2)
- [Redis Rate Limiting & Lua](/topics/redis-rate-limiting-and-lua)

## 16. Official Rust Documentation

- [Axum `extract` Module](https://docs.rs/axum/latest/axum/extract/index.html)
- [Axum `middleware` Module](https://docs.rs/axum/latest/axum/middleware/index.html)
