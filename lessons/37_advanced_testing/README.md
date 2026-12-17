# Lesson 37 — Advanced Testing

Covers documentation tests (`cargo test --doc`), macro-parameterized tests, property-based invariant checks, snapshot testing, trait-backed test doubles/spies (`OrderRepository`), and `#[tokio::test]` Axum API integration testing via `tower::ServiceExt::oneshot`.

## Ecosystem Tools (Production Upgrades)

- **Property testing:** [`proptest`](https://docs.rs/proptest) automatically shrinks failing inputs to minimal counterexamples.
- **Snapshot testing:** [`insta`](https://insta.rs/) manages multi-line JSON/HTML snapshots with `cargo insta review`.
- **Database integration:** [`sqlx::test`](https://docs.rs/sqlx/latest/sqlx/attr.test.html) provisions an isolated per-test Postgres database with migrations applied, and [`testcontainers`](https://docs.rs/testcontainers) spins up ephemeral Postgres/Redis containers in CI.

## Exercises

1. Add a failing test case for empty `sku` (`POST /orders`) in `tests/api_integration.rs` verifying HTTP 400.
2. Add another doctest on `OrderRepository` or `build_api` and verify with `cargo test -p advanced_testing --doc`.

## Official Documentation

- [Rustdoc — Documentation Tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- [Tokio — Testing](https://tokio.rs/tokio/topics/testing)
