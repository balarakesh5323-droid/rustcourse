---
id: error-handling-architecture-thiserror
title: Error Handling Architecture — thiserror, Source Chains & HTTP Safety
shortDescription: "Separating `DomainError` vs `AppError`, `#[derive(thiserror::Error)]`, `Error::source()` chains, context wrapping, and leak-free 500s."
category: rust-backend-development
difficulty: intermediate
tags:
  - thiserror
  - anyhow
  - errors
  - source-chain
  - IntoResponse
  - security
aliases:
  - custom error types
  - error source chains
  - avoid information leakage
prerequisites:
  - option-and-result-error-handling
  - postgresql-and-sqlx-crud
related:
  - axum-middleware-and-extractors
projects:
  - 39_error_handling_architecture
lastUpdated: "2026-12-17"
officialDocs:
  - title: thiserror Crate Documentation
    url: https://docs.rs/thiserror/latest/thiserror/
  - title: anyhow Crate Documentation
    url: https://docs.rs/anyhow/latest/anyhow/
---

## 1. What Is It?

**Quick Explanation:** Production Rust services separate **domain errors** (business rule failures modeled with `thiserror` enums) from **infrastructure/context errors** (`ContextError` / `anyhow` preserving `Error::source()` chains) and **transport mapping** (`AppError -> IntoResponse`), logging internal details server-side while sanitizing HTTP 500 bodies.

**Deep Dive:** `#[derive(thiserror::Error)]` generates `Display`, `Error::source()`, and `From` implementations cleanly with zero runtime overhead. Combining `DomainError` (`Validation`, `NotFound`, `Conflict`) and `ContextError` inside `AppError` gives operators full causal chains (`creating user account -> caused by: storage I/O failure...`) in logs while never exposing DB credentials or table names to clients.

## 2. Why Does Rust Provide It?

Manual `impl Display + Error` boilerplate discourages rich structured error enums, and returning raw `err.to_string()` on 500 responses leaks sensitive backend internals.

## 3. When Should I Use It?

- **`thiserror`:** Libraries, domain modules, and typed HTTP `AppError` enums where callers match variants.
- **`anyhow` / `ContextExt`:** Application binaries, CLI tools, and wrapping driver errors with operational context (`with_context(|| ...)`).

## 4. When Should I Avoid It?

- Avoid returning `anyhow::Error` from a reusable library crate's public API—callers cannot exhaustively match opaque boxed errors.

## 5. Basic Syntax

```rust
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    #[error("resource '{entity}' with id '{id}' was not found")]
    NotFound { entity: &'static str, id: String },
}
```

## 6. Detailed Syntax

- **Transparent forwarding:** `#[error(transparent)] Domain(#[from] DomainError)`.
- **Walking source chains:** Loop over `err.source()` to format every underlying cause into structured logs.

## 7. Practical Examples

### [Repository Excerpt] Leak-Free `AppError::into_response` (`lessons/39_error_handling_architecture/src/lib.rs#L81-L109`)

```rust
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, public_message) = match &self {
            AppError::Domain(DomainError::Validation { .. }) => {
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", self.to_string())
            }
            AppError::Domain(DomainError::NotFound { .. }) => {
                (StatusCode::NOT_FOUND, "NOT_FOUND", self.to_string())
            }
            AppError::Domain(DomainError::Conflict(_)) => {
                (StatusCode::CONFLICT, "CONFLICT", self.to_string())
            }
            AppError::Internal(ctx) => {
                eprintln!("[internal error] {}", format_error_chain(ctx));
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    "an unexpected internal error occurred".to_string(),
                )
            }
        };
        (status, Json(PublicErrorBody { error: public_message, code })).into_response()
    }
}
```

## 8. Line-by-Line Explanation

1. `format_error_chain(ctx)` — Walks `source()` so server logs capture `"creating user account -> caused by: storage I/O failure..."`.
2. `"an unexpected internal error occurred"` — Returns a fixed safe message to clients, scrubbing DB hostnames/passwords from HTTP 500 bodies.

## 9. Common Mistakes

- **Returning `err.to_string()` on 500 errors:** Leaks Postgres schema/constraint names or Redis URLs (observed in Lesson 19/20 demos).
- **Discarding original errors with `.map_err(|_| MyError::Failed)`:** Loses root causes needed during incident debugging.

## 10. Compiler Errors and Solutions

- **`#[from]` conflict on two `sqlx::Error` variants**: Only one variant can derive `#[from]` for a given source type; convert explicitly or wrap distinct domain errors.

## 11. Best Practices

- Keep `DomainError` free of HTTP status codes; map domain variants to HTTP codes at the `AppError` transport layer.
- Include stable machine-readable error `code` strings (`VALIDATION_ERROR`, `NOT_FOUND`) in JSON error bodies.

## 12. Performance Considerations

- `thiserror` compiles to zero-cost `Display` and `From` implementations; avoid allocating context strings eagerly (`with_context(|| ...)` evaluates lazily only on `Err`).

## 13. Security Considerations

- Never serialize internal `Error::source()` chains into external API responses.

## 14. Production-Quality Usage

- **Beginner-friendly:** `.expect("db failed")` or `String` errors.
- **Idiomatic:** `thiserror` `DomainError` + `AppError -> IntoResponse`.
- **Production-ready:** `DomainError` + lazy `with_context(|| ...)` source chains + structured server logging + sanitized HTTP 500 JSON responses with machine codes.

## 15. Related Topics

- [Option & Result Error Handling](/topics/option-and-result-error-handling)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)

## 16. Official Rust Documentation

- [`thiserror` Docs](https://docs.rs/thiserror/latest/thiserror/)
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)
