---
id: advanced-testing-doctests-and-mocks
title: Advanced Testing — Doctests, Parameterized, Property & API Mocks
shortDescription: "Runnable `///` doctests, macro-parameterized suites, property invariants, JSON snapshots, trait test doubles, and `#[tokio::test]` Axum integration."
category: rust-backend-development
difficulty: advanced
tags:
  - doctests
  - mocking
  - property-testing
  - snapshots
  - tokio-test
  - oneshot
aliases:
  - documentation tests
  - test doubles
  - snapshot testing
prerequisites:
  - testing-fundamentals-and-fixtures
  - axum-servers-routing-and-handlers
related:
  - traits-and-generics
  - postgresql-and-sqlx-crud
projects:
  - 37_advanced_testing
lastUpdated: "2026-12-17"
officialDocs:
  - title: Rustdoc - Documentation Tests
    url: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html
  - title: Tokio - Testing
    url: https://tokio.rs/tokio/topics/testing
---

## 1. What Is It?

**Quick Explanation:** Beyond basic unit tests, Rust supports executable **doctests** inside `///` comments, **macro-parameterized** test tables, **property-based** invariant checks, **snapshot** assertions, trait-backed **test doubles** (`InMemoryOrderRepo`), and async **`#[tokio::test]`** integration suites via `tower::ServiceExt::oneshot`.

**Deep Dive:** Defining clean repository traits (`trait OrderRepository: Send + Sync + 'static`) lets business handlers run in milliseconds against in-memory fakes/spies in unit tests, while `sqlx::test` and `testcontainers` verify SQL queries against real ephemeral PostgreSQL instances in integration pipelines.

## 2. Why Does Rust Provide It?

Doctests keep API documentation examples guaranteed to compile and pass, while trait-based test doubles separate HTTP/business-logic verification from external network latency.

## 3. When Should I Use It?

- **Doctests:** Public library functions and invariant examples (`cargo test --doc`).
- **Trait fakes/spies:** Testing HTTP validation, status codes, and call counts without DB spin-up.
- **`#[tokio::test]` + `oneshot`:** End-to-end Axum router/extractor/middleware testing.

## 4. When Should I Avoid It?

- Never rely *only* on in-memory repository mocks to validate SQL syntax, constraints, or transactions—pair them with real Postgres integration tests (`sqlx::test` / Lesson 19).

## 5. Basic Syntax

```rust
/// ```rust
/// use advanced_testing::apply_discount_cents;
/// assert_eq!(apply_discount_cents(10_000, 15), 8_500);
/// ```
pub fn apply_discount_cents(subtotal: u64, pct: u8) -> u64 { ... }
```

## 6. Detailed Syntax

- **Parameterized macro:** `discount_cases! { zero: (5000, 0) => 5000, half: (5000, 50) => 2500 }` expands each row into its own named `#[test]`.

## 7. Practical Examples

### [Repository Excerpt] Trait Test Double & Axum `oneshot` Test (`lessons/37_advanced_testing/src/lib.rs#L39-L55`, `tests/api_integration.rs#L7-L28`)

```rust
pub trait OrderRepository: Send + Sync + 'static {
    fn insert(&self, sku: String, total_cents: u64) -> impl Future<Output = Result<Order, String>> + Send;
    fn find_by_id(&self, id: i64) -> impl Future<Output = Result<Option<Order>, String>> + Send;
}

let create_res = app.clone().oneshot(create_req).await.expect("oneshot");
assert_eq!(create_res.status(), StatusCode::CREATED);
```

## 8. Line-by-Line Explanation

1. `OrderRepository: Send + Sync + 'static` — Allows `Arc<R>` inside `Router` without `#[async_trait]` allocation overhead.
2. `app.clone().oneshot(create_req).await` — Tests full JSON deserialization, routing, and response serialization in memory.

## 9. Common Mistakes

- **Mocking away SQL invariants:** Over-mocking hides Postgres constraint errors (`23505`, `23514`) and transaction isolation bugs.

## 10. Compiler Errors and Solutions

- **`doctest` fails on private item**: Doctests run as external crates—only `pub` items can be tested in `///` examples.

## 11. Best Practices

- Use `proptest` for shrinking edge cases and `insta` for large API response snapshots in production repos.
- Pair `InMemory*Repo` handler tests with `sqlx::test` / `testcontainers` DB suites.

## 12. Performance Considerations

- In-memory `oneshot` + fake repo suites execute thousands of HTTP tests per second in CI.

## 13. Security Considerations

- Always test negative authorization and validation cases (empty `sku`, malformed JSON, 401/403/404 paths) alongside happy paths.

## 14. Production-Quality Usage

- **Beginner-friendly:** Single happy-path `assert_eq!` in `main.rs`.
- **Idiomatic:** Doctests + parameterized tests + `#[tokio::test]` `oneshot` suites.
- **Production-ready:** `proptest` + `insta` snapshots + trait-backed handler tests + `sqlx::test` Postgres container integration tests.

## 15. Related Topics

- [Rust Testing Fundamentals & Fixtures](/topics/testing-fundamentals-and-fixtures)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)

## 16. Official Rust Documentation

- [Rustdoc — Documentation Tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [SQLx `#[sqlx::test]`](https://docs.rs/sqlx/latest/sqlx/attr.test.html)
