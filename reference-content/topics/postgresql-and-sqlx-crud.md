---
id: postgresql-and-sqlx-crud
title: PostgreSQL, SQLx Pools, Migrations & Transactions
shortDescription: "`PgPoolOptions`, compile-time `sqlx::migrate!`, parameterized queries (`$1`), `FromRow`, `RETURNING`, `AppError -> IntoResponse`, and ACID transactions."
category: rust-backend-development
difficulty: intermediate
tags:
  - postgres
  - sqlx
  - crud
  - migrations
  - transactions
  - AppError
aliases:
  - how do I use PostgreSQL
  - SQLx transactions
  - PgPool
prerequisites:
  - axum-servers-routing-and-handlers
  - option-and-result-error-handling
related:
  - jwt-authentication-and-argon2
  - serde-serialization-and-json
projects:
  - 19_axum_postgres_and_crud
  - 22_jwt_auth
lastUpdated: "2026-12-17"
officialDocs:
  - title: SQLx Crate Documentation
    url: https://docs.rs/sqlx/latest/sqlx/
  - title: SQLx PgPoolOptions
    url: https://docs.rs/sqlx/latest/sqlx/postgres/struct.PgPoolOptions.html
---

## 1. What Is It?

**Quick Explanation:** `sqlx` is an async, pure-Rust SQL toolkit. In Axum services, `PgPool` is shared directly via `State<PgPool>`, SQL migrations run automatically via `sqlx::migrate!("./migrations")`, parameters bind safely via `.bind(...)` (`$1`, `$2`), rows decode via `#[derive(sqlx::FromRow)]`, and multi-write flows stay atomic via `pool.begin()`.

**Deep Dive:** SQLx uses PostgreSQL's extended query protocol, separating SQL text from bound parameters to eliminate SQL injection. Using `INSERT/UPDATE ... RETURNING` retrieves server-generated IDs and `TIMESTAMPTZ` timestamps in one round-trip without read-after-write races. Wrapping `sqlx::Error` in an `AppError` enum that implements `From<sqlx::Error>` and `IntoResponse` lets handlers stay concise with `?`.

## 2. Why Does Rust Provide It?

Traditional ORMs hide query behavior and N+1 costs. SQLx keeps real PostgreSQL SQL explicit—checked against Rust types and embedded migrations—while staying async and connection-pooled.

## 3. When Should I Use It?

- Any relational database persistence in Tokio/Axum services.
- `fetch_optional` + `.ok_or_else(|| AppError::NotFound(...))?` for single-row lookups/updates.
- `pool.begin()` + `&mut *tx` + `tx.commit().await?` whenever 2+ SQL statements must commit or roll back atomically.

## 4. When Should I Avoid It?

- Avoid passing `format!("... {}", user_input)` into `sqlx::query`—always use `.bind(...)`.
- Avoid wrapping `PgPool` in `Arc<Mutex<PgPool>>`; `PgPool` is already cheaply `Clone` and thread-safe (`Arc`-backed internally).

## 5. Basic Syntax

```rust
let pool = PgPoolOptions::new()
    .max_connections(5)
    .acquire_timeout(Duration::from_secs(3))
    .connect(&database_url)
    .await?;

sqlx::migrate!("./migrations").run(&pool).await?;
```

## 6. Detailed Syntax

- **Parameterized CRUD:**
  - `fetch_one(&pool)` — errors with `RowNotFound` if 0 rows.
  - `fetch_optional(&pool)` — returns `Result<Option<T>, sqlx::Error>` (maps cleanly to 404).
  - `execute(&pool)` — returns `PgQueryResult` with `.rows_affected()` (for `DELETE`).
- **Transactions:** `let mut tx = pool.begin().await?;` → pass `&mut *tx` → `tx.commit().await?;` (dropping `tx` without `commit()` rolls back automatically).

## 7. Practical Examples

### [Repository Excerpt] `AppError`, `UPDATE ... RETURNING` & Transaction Rollback (`lessons/19_axum_postgres_and_crud/src/main.rs#L526-L533, L752-L786, L867-L883`)

```rust
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

async fn update_post_route(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    Json(new): Json<NewPost>,
) -> Result<Json<Post>, AppError> {
    let post = sqlx::query_as::<_, Post>(
        "UPDATE posts SET title = $1, tag = $2 WHERE id = $3
         RETURNING id, title, tag, created_at",
    )
    .bind(new.title)
    .bind(new.tag)
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("no post with id {id}")))?;
    Ok(Json(post))
}
```

### [Repository Excerpt] Migration (`lessons/19_axum_postgres_and_crud/migrations/20260101000000_create_posts.sql#L12-L17`)

```sql
CREATE TABLE posts (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title TEXT NOT NULL,
    tag TEXT NOT NULL CHECK (char_length(tag) <= 20),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## 8. Line-by-Line Explanation

1. `impl From<sqlx::Error> for AppError` — Enables `.await?` inside every handler to convert DB errors into `AppError` automatically.
2. `UPDATE ... RETURNING` + `.fetch_optional(&pool)` — Atomically updates and returns the row if `id` exists, or yields `None` → 404.
3. `CHECK (char_length(tag) <= 20)` — Enforces schema invariants at the database layer as well.

## 9. Common Mistakes

- **Logging raw `DATABASE_URL` (`19_axum_postgres_and_crud/src/main.rs:115, 927`):** Prints credentials in plaintext to stdout/stderr; redact passwords before logging.
- **Leaking raw `sqlx::Error` to HTTP clients (`src/main.rs:782`):** Returning `err.to_string()` in 500 JSON exposes table/constraint names. Map SQLSTATE codes (`23505` unique violation → 409, `23514` check violation → 400) and return generic messages for 500s.
- **Non-transactional check-then-update (`22_jwt_auth/src/main.rs:1252-1286`):** Checking `used_at` in Rust and updating in two queries allows race conditions; use `UPDATE ... WHERE used_at IS NULL RETURNING ...` inside a transaction.
- **Unbounded pagination (`src/main.rs:831-847`):** Clamp `per_page` (e.g. `1..=100`) and run `COUNT` + `SELECT` inside a read transaction if strict page-total consistency is required.

## 10. Compiler Errors and Solutions

- **`E0277: &PgPool does not implement Executor` inside tx**: Pass `&mut *tx`, not `&tx` or `&mut tx`.
- **`error returned from database: ...` on `sqlx::query!` macro**: `sqlx::query!` requires a live DB or `.sqlx` offline cache at compile time; `sqlx::query_as::<_, Post>` works without compile-time DB connectivity.

## 11. Best Practices

- Always set `acquire_timeout` and `max_connections` on `PgPoolOptions`.
- Map `sqlx::Error::Database(db_err)` SQLSTATE codes (`23505`, `23503`, `23514`) cleanly to 409/400 instead of 500.
- Never `.expect()` on runtime SQL queries in request handlers (avoid Lesson 22's `.expect("db query")` pattern—use `?`).

## 12. Performance Considerations

- Combine `INSERT`/`UPDATE` + `RETURNING` to halve DB round-trips.
- For keyset/cursor pagination on huge tables, prefer `WHERE (created_at, id) < ($1, $2)` over large `OFFSET`s.

## 13. Security Considerations

- Always bind parameters (`$1`, `$2`)—never string-interpolate SQL.
- Redact `DATABASE_URL` in logs and sanitize 500 error responses.
- Consider Postgres Row-Level Security (RLS) for defense-in-depth multi-tenancy (Lesson 25 Exercise 7).

## 14. Production-Quality Usage

- **Beginner-friendly:** `.fetch_one(&pool).await.unwrap()` and `err.to_string()` in responses.
- **Idiomatic:** `fetch_optional` + `ok_or_else` + `AppError` with `From<sqlx::Error>`.
- **Production-ready:** Redacted startup logging, SQLSTATE-aware `AppError` (`23505` → 409, `23514` → 400, 500 sanitized + logged server-side), clamped pagination, and ACID transactions (`&mut *tx`).

## 15. Related Topics

- [Option & Result Error Handling](/topics/option-and-result-error-handling)
- [JWT Authentication & Argon2id](/topics/jwt-authentication-and-argon2)
- [Multi-Tenancy Architecture](/topics/multi-tenancy-architecture)

## 16. Official Rust Documentation

- [SQLx Crate Docs](https://docs.rs/sqlx/latest/sqlx/)
- [PostgreSQL SQLSTATE Error Codes](https://www.postgresql.org/docs/current/errcodes-appendix.html)
