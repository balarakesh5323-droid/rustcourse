# Lesson 19 — axum + Postgres: Real CRUD

Lesson 18's capstone kept posts in an `Arc<Mutex<Vec<Post>>>` — honest
work for a tutorial, not for a product. This lesson swaps the store for
a real PostgreSQL database and builds the CRUD every backend actually
runs on: create, find all, find by id, update, delete — plus the pieces
that make a database-backed service trustworthy: pools, migrations,
bind parameters (no SQL injection), error mapping, and transactions.
Two modes, like Lessons 16/18: the guided tour by default, or
`--serve` for the same API on `http://127.0.0.1:3002` for real.

## Concepts covered

| Concept | Key idea |
|---|---|
| `PgPool` | `PgPoolOptions::new().max_connections(5).acquire_timeout(...).connect(&url)` — connections are handed out and back, so no per-request TCP + auth. The pool is `Clone + Send + Sync`: the ideal axum `State`. No `DATABASE_URL`? The lesson exits with setup instructions instead of a stack trace. |
| Migrations | `sqlx::migrate!("./migrations")` embeds versioned `.sql` files **at compile time**; `.run(&pool)` applies each exactly once, tracked in `_sqlx_migrations`. The schema evolves together with the code. |
| Binds (`$1`, `$2`) | Values travel **separately** from the SQL text (Postgres' extended query protocol): the statement is compiled once, every bound value is pure data. `'; DROP TABLE posts; --` gets stored — as a title. Never build SQL with `format!`. |
| `INSERT ... RETURNING` | `fetch_one` hands the stored row back — `id` and `created_at` come from the database, not the client. One round trip. |
| `fetch_one` / `fetch_optional` / `fetch_all` | Exactly 1 row or an error / 0-or-1 rows as `Option` / 0-or-more as `Vec`. Find-by-id uses `fetch_optional`: `None` is **data**, not an error — `ok_or_else` turns it into a 404 when the HTTP layer needs one. |
| `UPDATE ... RETURNING` | The changed row comes back, or there was no row to change (`None` → 404). One atomic statement — no SELECT-then-UPDATE race between two requests. |
| `execute` + `rows_affected` | Statements with no rows to return answer with a result summary: `1` deleted, or `0` (nothing had that id — a 404). |
| Pagination & filtering | `LIMIT $n OFFSET $m` (binds!), and the optional-filter pattern `WHERE ($1::text IS NULL OR tag = $1)` — bind `None` for no filter, `Some("sqlx")` to narrow. One query, both modes. |
| `#[derive(sqlx::FromRow)]` | Columns map to fields by name. Postgres `BIGINT` is `i64` — don't fight the database's types; meet them halfway (`u32` doesn't even compile; see exercise 3). |
| `TIMESTAMPTZ` + chrono | `created_at: DateTime<Utc>` via sqlx's `chrono` feature; the column is `DEFAULT now()` — the DB owns timestamps. |
| Errors as HTTP | Handlers return `Result<impl IntoResponse, AppError>`; `?` lifts `sqlx::Error` in through `From`; `IntoResponse` decides status + JSON body. `NotFound → 404`, database errors `→ 500` (exercise 5 refines that). Lessons 8 + 10, doing real work. |
| Transactions | `pool.begin()` checks out a connection; statements run through `&mut *tx`; `commit` makes it permanent, `rollback` erases it. Drop a `tx` uncommitted and it rolls back for you — atomicity for free. |
| Checked queries | `sqlx::query_as!(Post, sql, args)` validates SQL, columns, and types against a **live** database at compile time — the build needs `DATABASE_URL` (or `cargo sqlx prepare`). Runtime `query_as::<_, Post>` needs no DB at build time; this lesson uses runtime queries so the tour compiles anywhere. |

## Real-world notes

- **Binds, always.** String-concatenated SQL is the injection hole;
  binds make injection impossible *by construction* — a value never
  becomes SQL. Section 2 stores a literal `DROP TABLE` payload and the
  table survives.
- **The database owns identity and time.** `GENERATED ALWAYS AS
  IDENTITY` and `DEFAULT now()` mean `NewPost` has no `id` and no
  `created_at` — clients never send what the server generates (the
  same rule Lesson 16 taught with its JSON shapes).
- **Constraints are the last line of validation.** The `CHECK
  (char_length(tag) <= 20)` held even though nothing in Rust stopped
  the bad row. Map SQLSTATE codes to statuses in production: `23514`
  check → 400, `23505` unique → 409, `08xxx` connection → 503.
- **`RETURNING` kills read-after-write races.** `UPDATE ... RETURNING`
  is one statement: the confirmation and the new row come from the
  same atomic operation.
- **The pool IS the state.** `State<PgPool>` replaces
  `Arc<Mutex<Vec<..>>>` entirely — cheap to clone, hands out
  connections as requests need them. Concurrency stops being your
  problem at the storage layer.
- **Never leak database internals to clients.** Log the full error;
  send a generic message. This lesson's `AppError` is deliberately
  naive so exercise 5 can fix it.
- **Deterministic demos:** `TRUNCATE ... RESTART IDENTITY` resets both
  the table and the id sequence, so every run of the tour starts from
  the same slate.
- Beyond this lesson: pool tuning (`max_lifetime`, `test_before_acquire`),
  offline checked queries (`cargo sqlx prepare` for CI builds without
  a DB), `testcontainers` for real integration tests, and `diesel` /
  `sea-orm` if you'd rather have an ORM than SQL.

## Run it

First, a Postgres. Quickest way (Docker):

```bash
docker run -d --name rustdemo-postgres \
    -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo \
    -p 5433:5432 postgres:17-alpine
```

Then, from the repository root:

```bash
cargo run -p axum_postgres_and_crud             # the guided tour
cargo run -p axum_postgres_and_crud -- --serve  # the API, for real, on :3002
```

The lesson reads `DATABASE_URL` when you set it; without it, it uses
`postgres://postgres:postgres@127.0.0.1:5433/rustdemo` (the container
above). No reachable Postgres → the lesson prints the setup commands
above and exits. (Or press the run button next to `main` in RustRover.)

## Exercises

1. **The compile-time checked query.** In `find_by_id()`, uncomment the
   `sqlx::query_as!` probe and build with **no** `DATABASE_URL` set.
   The macro reaches for the database at compile time:
   `error: set `DATABASE_URL` to use query macros online, or run
   `cargo sqlx prepare` to update the query cache`. Now set
   `DATABASE_URL` at the container and build again: it compiles, runs,
   and your query is type-checked against the real schema. While it's
   uncommented, misspell a column (`taag`) and watch the *build*
   itself fail: `error returned from database: column "taag" does not
   exist`. Comment it back.
2. **The bind count.** In `create_and_injection()`, uncomment the
   probe: an `INSERT` with two `$n` placeholders but one `.bind()`.
   Panics at execute time:
   ``called `Result::unwrap()` on an `Err` value: ``Database(PgDatabaseError { ... code: "08P01", message: "bind message supplies 1 parameters, but prepared statement \"sqlx_s_3\" requires 2" ... })``
   — the *server* refuses the mismatch; nothing is inserted. (The
   statement name `sqlx_s_N` varies per run; the message is the
   point.) Comment it back.
3. **The database's types are the API.** In `find_by_id()`, uncomment
   the `WrongId` probe — it decodes `BIGINT` into `String`. Runs, then
   panics per row:
   ``ColumnDecode { index: "\"id\"", source: "mismatched types; Rust type `alloc::string::String` (as SQL type `TEXT`) is not compatible with SQL type `INT8`" }``.
   Now try `id: u32` instead: you don't even get to run — sqlx
   implements neither `Decode` nor `Type` for `u32`, so rustc rejects
   it with `error[E0277]: the trait bound `u32: sqlx::Decode<'_, Postgres>` is not satisfied`.
   `BIGINT` is `i64`; meet the database halfway. Comment it back.
4. **The constraint fires.** In `transactions()`, uncomment the probe:
   an insert with a 30-char tag against the 20-char `CHECK`. Panics
   with SQLSTATE `23514`:
   ``Database(PgDatabaseError { ... code: "23514", message: "new row for relation \"posts\" violates check constraint \"posts_tag_check\"" ... })``.
   This is the error exercise 5 teaches you to map to a 400. Comment
   it back.
5. **Refine the error mapping.** `AppError::Database` currently returns
   `err.to_string()` with a 500 — fine for a tutorial, a leak in
   production. Make it production-grade: match on the SQLSTATE via
   `sqlx::error::DatabaseError::code()` (the trait is implemented by
   `PgDatabaseError`); `"23514"` → 400 with the constraint message,
   `"23505"` → 409, anything else: log the details (they're going to
   your log sink, not the client) and return a generic
   `"internal server error"`. Verify through `--serve`: POST a
   30-char tag → 400, not 500 with Postgres internals in the body.
6. **One-query pagination.** `list_posts` runs two queries (a `count`
   and the page). Collapse to one with a window function:
   `SELECT id, title, tag, created_at, count(*) OVER () AS total FROM posts ...`
   — every row carries the filtered total. Decode into a struct with
   the four post fields plus `total: i64` (derive `FromRow` +
   `Serialize`), take the total from row 0 (or 0 when empty), and
   drop the count query. Rerun the capstone self-test: same output,
   one round trip.
7. **Search filter (stretch).** Add `?q=` to the list endpoint:
   `WHERE ($2::text IS NULL OR title ILIKE '%' || $2 || '%')`, bound
   like everything else. Note the bind *inside* the expression —
   still data, still injection-safe. (`ILIKE` is Postgres'
   case-insensitive `LIKE`.)

## What's next

The data is real now: pools, migrations, CRUD with the full status-code
contract, transactions. What a real service still lacks is *who may do
what*: auth done properly (sessions/JWT as an extractor + middleware
pair — Lesson 18's `require_auth` was a placeholder), observability
(`tower-http`'s TraceLayer, request ids, metrics), config and secrets
handling, and integration tests (`testcontainers` spins a throwaway
Postgres per test run). The database made the backend honest; the next
hard part is letting the right people in.

**Lesson 20** picks up the other half of every real app: user *files*.
Postgres stores rows; object storage stores blobs — the S3 API from
Rust (put/get/list/delete, presigned URLs, multipart uploads), with an
axum upload endpoint that streams bytes straight through to the bucket.