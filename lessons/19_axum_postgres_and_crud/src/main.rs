// ============================================================================
// Lesson 19 — axum + Postgres: real CRUD
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p axum_postgres_and_crud             # the guided tour
//     cargo run -p axum_postgres_and_crud -- --serve  # the real server
//
// BOTH MODES NEED A RUNNING POSTGRES. Quickest way (Docker):
//
//     docker run -d --name rustdemo-postgres \
//         -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo \
//         -p 5433:5432 postgres:17-alpine
//
// The lesson reads DATABASE_URL when you set it; without it, it uses
// postgres://postgres:postgres@127.0.0.1:5433/rustdemo.
//
// Lesson 18's capstone kept posts in an Arc<Mutex<Vec<Post>>>. This
// lesson swaps that in-memory store for a real PostgreSQL database and
// builds the CRUD every backend actually runs on:
//
//   create (INSERT ... RETURNING)     find all (pagination + filtering)
//   find by id (fetch_optional)       update (UPDATE ... RETURNING)
//   delete (rows_affected)            plus: bind parameters (no SQL
//   injection), migrations, pools, error mapping, transactions.
//
// Callbacks:
//   - the router, extractors, State<T>      (Lessons 16/18)
//   - serde shapes: Json in, Json out       (Lesson 17)
//   - Result + `?` everywhere               (Lesson 8)
//   - IntoResponse is a trait you impl      (Lesson 10)
//   - oneshot-driven self-test, --serve     (Lessons 16/18)
//
// TWO MODES:
//
//   default      The guided tour: nine sections. Sections 1-8 talk to
//                Postgres DIRECTLY (pool, SQL, transactions); section 9
//                wires it all into the Lesson 18 router.
//   -- --serve   Skip the tour and serve the capstone API for real on
//                http://127.0.0.1:3002 until Ctrl-C.
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::time::Duration;

use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Query, Request, State},
    http::{Method, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18)

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    let pool = the_pool_and_schema().await;

    create_and_injection(&pool).await;
    find_all(&pool).await;
    find_by_id(&pool).await;
    update_post(&pool).await;
    delete_post(&pool).await;
    errors_as_http(&pool).await;
    transactions(&pool).await;
    capstone(&pool).await;

    println!("That's CRUD on a real database — the shape every backend has.");
    println!("    cargo run -p axum_postgres_and_crud -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// THE POOL AND THE SCHEMA — the two setup pieces every axum+sqlx app
/// starts with:
///
///   1. A POOL. Opening a TCP connection + authenticating per request
///      is slow. sqlx keeps up to `max_connections` connections ready
///      and hands them out and back. The pool is Clone + Send + Sync —
///      the perfect axum State (section 9).
///   2. MIGRATIONS. Schema changes live in versioned .sql files,
///      embedded into the binary AT COMPILE TIME and applied at
///      startup, each exactly once (tracked in _sqlx_migrations).
///      The database evolves together with the code.
///
/// Then one reset — TRUNCATE ... RESTART IDENTITY — so every run of
/// this tour starts from the same slate (deterministic output).
async fn the_pool_and_schema() -> PgPool {
    println!("== 1. The pool and the schema ==");

    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        println!("  DATABASE_URL not set — using the lesson default");
        String::from("postgres://postgres:postgres@127.0.0.1:5433/rustdemo")
    });

    let pool = match PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&url)
        .await
    {
        Ok(pool) => {
            println!("  connected: {url}");
            pool
        }
        Err(err) => {
            eprintln!("could not connect to {url}: {err}");
            eprintln!();
            eprintln!("start a Postgres (Docker):");
            eprintln!(
                "  docker run -d --name rustdemo-postgres -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo -p 5433:5432 postgres:17-alpine"
            );
            eprintln!();
            eprintln!("or point DATABASE_URL at any Postgres you have:");
            eprintln!("  PowerShell:  $env:DATABASE_URL = \"postgres://user:pass@host:5432/db\"");
            eprintln!("  bash:        export DATABASE_URL=postgres://user:pass@host:5432/db");
            std::process::exit(1);
        }
    };

    // Migrations: embedded at compile time, applied once each at runtime.
    let migrator = sqlx::migrate!("./migrations");
    for m in migrator.iter() {
        println!("  migration {} — {}", m.version, m.description);
    }
    migrator
        .run(&pool)
        .await
        .expect("migrations should apply cleanly");

    reset_slate(&pool).await;

    println!();
    println!("The pool is the app's database handle from here on: one value,");
    println!("cloned into handlers, handing out connections as they're needed.");

    println!();
    pool
}

/// CREATE — INSERT ... RETURNING, and the one security rule that
/// matters more than any other in this lesson:
///
///   NEVER build SQL with format!/push_str. Use $1, $2, ... binds.
///
/// Binds travel SEPARATELY from the SQL text (Postgres' extended
/// query protocol): the statement is compiled once, and every bound
/// value is treated as pure data. A title of `'; DROP TABLE posts; --`
/// is stored as, well, a title.
async fn create_and_injection(pool: &PgPool) {
    println!("== 2. Create: INSERT ... RETURNING, and no SQL injection ==");

    let post = sqlx::query_as::<_, Post>(
        "INSERT INTO posts (title, tag) VALUES ($1, $2)
         RETURNING id, title, tag, created_at",
    )
    .bind("hello postgres")
    .bind("sqlx")
    .fetch_one(pool)
    .await
    .expect("insert");
    println!(
        "  created: {:?} (id {}, tag {})",
        post.title, post.id, post.tag
    );
    println!("  RETURNING hands the stored row back — id and created_at are the DB's");

    // The injection attempt — stored as DATA:
    let attack = "'; DROP TABLE posts; --";
    let stored = sqlx::query_as::<_, Post>(
        "INSERT INTO posts (title, tag) VALUES ($1, $2)
         RETURNING id, title, tag, created_at",
    )
    .bind(attack)
    .bind("payload")
    .fetch_one(pool)
    .await
    .expect("insert the payload");
    println!("  stored literally: {:?}", stored.title);

    // ...and the table is still there:
    let (rows,): (i64,) = sqlx::query_as("SELECT count(*) FROM posts")
        .fetch_one(pool)
        .await
        .expect("count");
    println!("  the table survived: {rows} rows");

    println!();
    println!("Had this been format!(\"... VALUES ('{{title}}')\"), the attack string");
    println!("would have ended the INSERT and started a DROP. Binds make that");
    println!("impossible by construction — a value never becomes SQL.");

    // Exercise 2: the wrong number of binds is caught at EXECUTE time.
    // Uncomment and watch (then comment it back):
    //
    // sqlx::query("INSERT INTO posts (title, tag) VALUES ($1, $2)")
    //     .bind("only one bind")
    //     .execute(pool)
    //     .await
    //     .unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    Database(PgDatabaseError { severity: Error, code: "08P01",
    //    message: "bind message supplies 1 parameters, but prepared
    //    statement \"sqlx_s_3\" requires 2", ... }) — the prepared
    //    statement's name (sqlx_s_N) varies per run; the message is
    //    the point: the SERVER refuses the bind, nothing is inserted.

    println!();
}

/// FIND ALL — SELECT with the two things every list endpoint needs:
/// pagination (LIMIT/OFFSET, as binds) and filtering (the
/// `$n IS NULL OR col = $n` pattern — one query, filter on or off),
/// ordered newest-first.
async fn find_all(pool: &PgPool) {
    println!("== 3. Find all: pagination, filtering, ordering ==");

    let all = sqlx::query_as::<_, Post>(
        "SELECT id, title, tag, created_at FROM posts
         ORDER BY created_at DESC, id DESC",
    )
    .fetch_all(pool)
    .await
    .expect("select all");
    for post in &all {
        println!("  [{}] {:?} (id {})", post.tag, post.title, post.id);
    }
    println!("  (ORDER BY created_at DESC, id DESC — newest first; the id");
    println!("   tiebreaker keeps same-instant rows in a stable order)");

    // LIMIT/OFFSET — page size and offset are DATA too:
    let page = sqlx::query_as::<_, Post>(
        "SELECT id, title, tag, created_at FROM posts
         ORDER BY created_at DESC, id DESC
         LIMIT $1 OFFSET $2",
    )
    .bind(1_i64)
    .bind(0_i64)
    .fetch_all(pool)
    .await
    .expect("page");
    println!("  LIMIT 1 OFFSET 0 -> {} row(s)", page.len());

    // The optional-filter pattern: bind None and the filter is a no-op;
    // bind Some("sqlx") and it narrows. One query, both modes:
    let filtered = sqlx::query_as::<_, Post>(
        "SELECT id, title, tag, created_at FROM posts
         WHERE ($1::text IS NULL OR tag = $1)
         ORDER BY created_at DESC, id DESC",
    )
    .bind(None::<&str>)
    .fetch_all(pool)
    .await
    .expect("filter none");
    println!("  filter tag=None     -> {} row(s)", filtered.len());

    let filtered = sqlx::query_as::<_, Post>(
        "SELECT id, title, tag, created_at FROM posts
         WHERE ($1::text IS NULL OR tag = $1)
         ORDER BY created_at DESC, id DESC",
    )
    .bind(Some("sqlx"))
    .fetch_all(pool)
    .await
    .expect("filter some");
    println!("  filter tag=Some(\"sqlx\") -> {} row(s)", filtered.len());

    println!();
    println!("Pagination and filtering are just SQL — the \"framework\" part");
    println!("is typing the results into your structs (#[derive(FromRow)]).");

    println!();
}

/// FIND BY ID — `fetch_optional` turns "zero or one rows" into
/// `Option<Post>`. The three fetch modes, all in one lesson:
///
///   fetch_one       exactly 1 row or an error   (section 2's RETURNING)
///   fetch_optional  0 or 1 rows -> Option       (find by id — this)
///   fetch_all       0 or more rows -> Vec       (section 3)
async fn find_by_id(pool: &PgPool) {
    println!("== 4. Find by id: fetch_optional -> Option ==");

    let found: Option<Post> =
        sqlx::query_as::<_, Post>("SELECT id, title, tag, created_at FROM posts WHERE id = $1")
            .bind(1_i64)
            .fetch_optional(pool)
            .await
            .expect("query");
    match &found {
        Some(post) => println!("  id 1    -> found: {:?}", post.title),
        None => println!("  id 1    -> not found"),
    }

    let missing: Option<Post> =
        sqlx::query_as::<_, Post>("SELECT id, title, tag, created_at FROM posts WHERE id = $1")
            .bind(999_i64)
            .fetch_optional(pool)
            .await
            .expect("query");
    println!(
        "  id 999  -> {} (a 404 in waiting)",
        if missing.is_none() {
            "None"
        } else {
            "SOMEHOW FOUND"
        }
    );

    println!();
    println!("None here is not an error — it's data. `ok_or`/`ok_or_else`");
    println!("turns it into one when the HTTP layer needs a 404 (section 7).");

    // Exercise 1: the compile-time CHECKED query macro. `sqlx::query_as!`
    // is the checked twin of this lesson's runtime `query_as::<_, Post>`:
    // it connects to the database AT COMPILE TIME and validates the SQL,
    // the column names, and the Rust types against the real schema —
    // typos become build errors instead of runtime 500s. The catch:
    // the BUILD needs DATABASE_URL (or `cargo sqlx prepare` offline
    // data). Uncomment and build with no DATABASE_URL set (then
    // comment it back):
    //
    // let _checked: Post = sqlx::query_as!(
    //     Post,
    //     "SELECT id, title, tag, created_at FROM posts WHERE id = $1",
    //     1_i64
    // )
    // .fetch_one(pool)
    // .await
    // .unwrap();
    // -> error: set `DATABASE_URL` to use query macros online, or run
    //    `cargo sqlx prepare` to update the query cache — the macro
    //    reaches for the database AT COMPILE TIME. Point DATABASE_URL
    //    at a running Postgres and it compiles AND runs — and misspell
    //    a column ("taag") and the BUILD itself fails: `error
    //    returned from database: column "taag" does not exist`.

    // Exercise 3: the database's types are the API. Postgres BIGINT
    // decodes into i64 — not String. Uncomment and run to watch the
    // row decode fail (then comment it back):
    // #[derive(sqlx::FromRow)]
    // struct WrongId { id: String, title: String, tag: String }
    // let _: Vec<WrongId> = sqlx::query_as("SELECT id, title, tag FROM posts")
    //     .fetch_all(pool)
    //     .await
    //     .unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    ColumnDecode { index: "\"id\"", source: "mismatched types;
    //    Rust type `alloc::string::String` (as SQL type `TEXT`) is not
    //    compatible with SQL type `INT8`" } — the row is fine; the
    //    struct's idea of it is not. (Try `id: u32` instead: you don't
    //    even get to run — sqlx implements neither `Decode` nor `Type`
    //    for u32, so rustc rejects it with E0277.)

    println!();
}

/// UPDATE — UPDATE ... WHERE id = $n RETURNING ...: the changed row
/// comes back, or there was no row to change (fetch_optional -> None,
/// which section 7 turns into a 404). One round trip, and no
/// SELECT-then-UPDATE race between two requests.
async fn update_post(pool: &PgPool) {
    println!("== 5. Update: UPDATE ... RETURNING ==");

    let updated: Option<Post> = sqlx::query_as::<_, Post>(
        "UPDATE posts SET title = $1, tag = $2 WHERE id = $3
         RETURNING id, title, tag, created_at",
    )
    .bind("hello, postgres")
    .bind("sqlx")
    .bind(1_i64)
    .fetch_optional(pool)
    .await
    .expect("update");
    match updated {
        Some(post) => println!("  id 1    -> updated, title is now {:?}", post.title),
        None => println!("  id 1    -> nothing to update"),
    }

    let ghost: Option<Post> = sqlx::query_as::<_, Post>(
        "UPDATE posts SET title = $1, tag = $2 WHERE id = $3
         RETURNING id, title, tag, created_at",
    )
    .bind("who am I updating")
    .bind("sqlx")
    .bind(999_i64)
    .fetch_optional(pool)
    .await
    .expect("update");
    println!(
        "  id 999  -> {} (no row matched — a 404 in waiting)",
        if ghost.is_none() {
            "None"
        } else {
            "SOMEHOW UPDATED"
        }
    );

    println!();
    println!("RETURNING makes update a read-write round trip: the response");
    println!("and the confirmation come from the same atomic statement.");

    println!();
}

/// DELETE — no RETURNING here: `.execute()` answers with a
/// PgQueryResult, and `rows_affected()` is the whole story: 1 row
/// deleted, or 0 (nothing had that id — a 404).
async fn delete_post(pool: &PgPool) {
    println!("== 6. Delete: rows_affected ==");

    let first = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(2_i64)
        .execute(pool)
        .await
        .expect("delete");
    println!(
        "  delete id 2      -> {} row(s) affected",
        first.rows_affected()
    );

    let again = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(2_i64)
        .execute(pool)
        .await
        .expect("delete again");
    println!(
        "  delete id 2 again -> {} row(s) affected (0 = it was already gone)",
        again.rows_affected()
    );

    println!();
    println!("execute() vs fetch_*(): statements with no rows to return");
    println!("answer with a result summary instead — rows_affected() is it.");

    println!();
}

/// ERRORS AS HTTP — the handler contract of every real axum app:
///
///   handlers return Result<impl IntoResponse, AppError>
///   `?` lifts sqlx::Error into AppError      (the From impl)
///   AppError: IntoResponse                   (status + JSON body)
///
/// Lessons 8 (Result) and 10 (traits you implement) doing real work.
/// The mapping here: NotFound -> 404, anything from the database ->
/// 500. A production app refines that (SQLSTATE 23514 check violations
/// are client errors -> 400; connection failures get LOGGED, and the
/// client gets a generic message — exercise 5).
async fn errors_as_http(pool: &PgPool) {
    println!("== 7. Errors: sqlx::Error -> HTTP ==");

    // The Ok path:
    match get_post_or_404(pool, 1).await {
        Ok(post) => println!("  get_post_or_404(1)  -> Ok({:?})", post.title),
        Err(err) => println!("  get_post_or_404(1)  -> Err({err})"),
    }

    // The 404 path — AppError -> Response, read back:
    let not_found = get_post_or_404(pool, 999).await.unwrap_err();
    let (status, body) = describe(not_found.into_response()).await;
    println!("  get_post_or_404(999) -> {status} {body}");

    // The 500 path — the DB's CHECK constraint says no:
    let rejected = insert_with_long_tag(pool).await.unwrap_err();
    let (status, body) = describe(rejected.into_response()).await;
    println!("  tag over 20 chars    -> {status} {body}");

    println!();
    println!("`?` + From<sqlx::Error> + IntoResponse: three small pieces, and");
    println!("every database failure leaves the app through the front door.");

    println!();
}

/// The helper the errors section is about: `?` on a sqlx call lifts
/// sqlx::Error into AppError (via From), and `ok_or_else` turns the
/// missing-row None into the 404 case. Two lines of plumbing.
async fn get_post_or_404(pool: &PgPool, id: i64) -> Result<Post, AppError> {
    sqlx::query_as::<_, Post>("SELECT id, title, tag, created_at FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("no post with id {id}")))
}

/// A guaranteed CHECK-violation: tag longer than the 20-char cap.
async fn insert_with_long_tag(pool: &PgPool) -> Result<(), AppError> {
    sqlx::query("INSERT INTO posts (title, tag) VALUES ($1, $2)")
        .bind("tag too long")
        .bind("x".repeat(30))
        .execute(pool)
        .await?;
    Ok(())
}

/// TRANSACTIONS — a group of writes that ALL land or NONE land.
/// `pool.begin()` checks out a connection and opens a transaction;
/// every statement runs through it; `commit` makes it permanent,
/// `rollback` erases it. Die mid-transaction and the database rolls
/// back on its own — atomicity for free.
///
/// The demo: insert, roll back, prove it's gone; insert, commit,
/// prove it's there.
async fn transactions(pool: &PgPool) {
    println!("== 8. Transactions: all or nothing ==");

    let (before,): (i64,) = sqlx::query_as("SELECT count(*) FROM posts")
        .fetch_one(pool)
        .await
        .expect("count");

    // Rollback: the row never existed.
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query("INSERT INTO posts (title, tag) VALUES ($1, $2)")
        .bind("this will never exist")
        .bind("rollback-demo")
        .execute(&mut *tx)
        .await
        .expect("insert in tx");
    tx.rollback().await.expect("rollback");
    let (after_rollback,): (i64,) = sqlx::query_as("SELECT count(*) FROM posts")
        .fetch_one(pool)
        .await
        .expect("count");
    println!("  insert + ROLLBACK -> count {before} -> {after_rollback} (row gone)");

    // Commit: the row is permanent.
    let mut tx = pool.begin().await.expect("begin");
    sqlx::query("INSERT INTO posts (title, tag) VALUES ($1, $2)")
        .bind("this is permanent")
        .bind("commit-demo")
        .execute(&mut *tx)
        .await
        .expect("insert in tx");
    tx.commit().await.expect("commit");
    let (after_commit,): (i64,) = sqlx::query_as("SELECT count(*) FROM posts")
        .fetch_one(pool)
        .await
        .expect("count");
    println!("  insert + COMMIT   -> count {after_rollback} -> {after_commit}");

    println!();
    println!("`&mut *tx` — the transaction derefs to the connection every");
    println!("statement runs on. Drop a tx without commit/rollback and it");
    println!("rolls back for you.");

    // Exercise 4: the error a real transaction exists to recover from.
    // Uncomment and watch the CHECK constraint fire (then comment it
    // back):
    //
    // sqlx::query("INSERT INTO posts (title, tag) VALUES ($1, $2)")
    //     .bind("constraint violation probe").bind("x".repeat(30))
    //     .execute(pool)
    //     .await
    //     .unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    Database(PgDatabaseError { severity: Error, code: "23514",
    //    message: "new row for relation \"posts\" violates check
    //    constraint \"posts_tag_check\"", detail: Some("Failing row
    //    contains (<id>, constraint violation probe, xxx...)") ... })
    //    — SQLSTATE 23514 (check_violation); the constraint name is
    //    the table + column + "_check". This is the error exercise 5
    //    teaches you to map to a 400.

    println!();
}

/// CAPSTONE — the Lesson 18 API, Postgres underneath. Same routes,
/// same JSON shapes, same status codes; the only change is where the
/// data lives:
///
///   POST   /api/v1/posts        create        (201)
///   GET    /api/v1/posts        find all      (200, paginated + ?tag=)
///   GET    /api/v1/posts/{id}   find by id    (200 / 404 JSON)
///   PUT    /api/v1/posts/{id}   update        (200 / 404)  <- Lesson 18's
///   DELETE /api/v1/posts/{id}   delete        (204 / 404)      exercise 5, delivered
///
/// State<PgPool>: the pool IS the state — Clone, cheap, handing out
/// connections. No Arc<Mutex<Vec<...>>> anywhere.
///
/// This exact app is what `-- --serve` puts on http://127.0.0.1:3002.
async fn capstone(pool: &PgPool) {
    println!("== 9. Capstone: the Lesson 18 API, now with Postgres ==");

    reset_slate(pool).await; // fresh ids -> a deterministic session
    let app = build_capstone(pool.clone());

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

    show(app.clone(), Method::GET, "/api/v1/posts", None).await;
    show(app.clone(), Method::GET, "/api/v1/posts?tag=axum", None).await;
    show(app.clone(), Method::GET, "/api/v1/posts/1", None).await;

    // The PUT Lesson 18's exercises asked for:
    show(
        app.clone(),
        Method::PUT,
        "/api/v1/posts/1",
        Some(r#"{"title":"routing IS fun","tag":"axum"}"#),
    )
    .await;
    show(app.clone(), Method::GET, "/api/v1/posts/1", None).await;

    show(app.clone(), Method::DELETE, "/api/v1/posts/2", None).await;
    show(app.clone(), Method::GET, "/api/v1/posts/2", None).await;

    show(app.clone(), Method::GET, "/api/v1/posts/999", None).await;
    show(app, Method::GET, "/api/v1/nope", None).await;

    println!();
    println!("  (exercises 5-7 in README.md extend this API — the self-test");
    println!("   above is your regression suite: rerun after every change.)");

    println!();
}

/// SERVE MODE — `cargo run -p axum_postgres_and_crud -- --serve`.
/// Same router as the capstone, real TCP on port 3002 (3000 is
/// Lesson 16's, 3001 is Lesson 18's). The slate resets at startup so
/// the API always starts from a known state. Runs until Ctrl-C.
async fn serve_for_real() {
    let pool = connect_pool().await;
    apply_migrations(&pool).await;
    reset_slate(&pool).await;

    let app = build_capstone(pool);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3002").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3002: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (Postgres-backed) ==");
    println!();
    println!(
        "  POST   /api/v1/posts          create   body: {{\"title\":\"...\",\"tag\":\"...\"}}"
    );
    println!("  GET    /api/v1/posts          find all (?page=&per_page=&tag=)");
    println!("  GET    /api/v1/posts/{{id}}     find by id (200 / 404 JSON)");
    println!("  PUT    /api/v1/posts/{{id}}     update   (200 / 404)");
    println!("  DELETE /api/v1/posts/{{id}}     delete   (204 / 404)");
    println!();
    println!("  try:  curl \"http://127.0.0.1:3002/api/v1/posts?tag=axum\"");
    println!();
    println!("serving on http://127.0.0.1:3002 — Ctrl-C to stop");

    axum::serve(listener, app).await.unwrap();
}

// ============================================================================
// The data layer
// ============================================================================

/// One post, straight out of a row. `#[derive(sqlx::FromRow)]` maps
/// COLUMNS to FIELDS by name (snake_case on both sides); `Serialize`
/// puts it in JSON responses (Lesson 17).
///
/// Note `id: i64`, not u32: Postgres BIGINT is 64-bit and sqlx maps
/// it to i64. Don't fight the database's type — meet it halfway.
#[derive(sqlx::FromRow, Serialize, Debug)]
struct Post {
    id: i64,
    title: String,
    tag: String,
    created_at: DateTime<Utc>,
}

/// What clients send to create/update. No id, no created_at — the
/// database owns those (Lesson 16's pattern: clients never send what
/// the server generates).
#[derive(Deserialize)]
struct NewPost {
    title: String,
    tag: String,
}

/// Query params for the list endpoint — Lesson 18's, unchanged.
/// `default = "fn"` keeps old clients working: absent -> 1 / 10.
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

/// The paginated envelope — same shape Lesson 18's capstone answered
/// with; only the source of the data changed.
#[derive(Serialize)]
struct Page<T> {
    page: u32,
    per_page: u32,
    total: usize,
    items: Vec<T>,
}

/// One JSON error shape for the whole API (Lesson 18's).
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The error contract of the whole API. Handlers return
/// `Result<impl IntoResponse, AppError>`; `?` lifts sqlx::Error in
/// through the From impl; IntoResponse decides the status + body.
#[derive(Debug)]
enum AppError {
    /// "No row with that id" — a 404.
    NotFound(String),
    /// Anything from the database — a 500. (Exercise 5 refines this:
    /// check violations are client errors, i.e. 400.)
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

/// Display too — error types that print themselves are error types
/// you can actually debug (Lesson 10's trait, again).
impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::NotFound(what) => write!(f, "NotFound({what})"),
            AppError::Database(err) => write!(f, "Database({err})"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(what) => (StatusCode::NOT_FOUND, what),
            AppError::Database(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

// ============================================================================
// The capstone app — Lesson 18's router, State<PgPool> instead of a
// Mutex<Vec<...>>
// ============================================================================

fn build_capstone(pool: PgPool) -> Router {
    Router::new()
        .nest(
            "/api/v1",
            Router::new()
                .route("/posts", get(list_posts).post(create_post))
                .route(
                    "/posts/{id}",
                    get(get_post).put(update_post_route).delete(remove_post),
                ),
        )
        .fallback(not_found_json)
        .with_state(pool)
}

async fn create_post(
    State(pool): State<PgPool>,
    Json(new): Json<NewPost>,
) -> Result<(StatusCode, Json<Post>), AppError> {
    let post = sqlx::query_as::<_, Post>(
        "INSERT INTO posts (title, tag) VALUES ($1, $2)
         RETURNING id, title, tag, created_at",
    )
    .bind(new.title)
    .bind(new.tag)
    .fetch_one(&pool)
    .await?;
    Ok((StatusCode::CREATED, Json(post)))
}

async fn list_posts(
    State(pool): State<PgPool>,
    Query(page): Query<PageQuery>,
) -> Result<Json<Page<Post>>, AppError> {
    let tag = page.tag.as_deref();

    // Two queries: the total (for the envelope), then the page itself.
    // (Exercise 6: one query with `count(*) OVER ()`.)
    let (total,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM posts WHERE ($1::text IS NULL OR tag = $1)")
            .bind(tag)
            .fetch_one(&pool)
            .await?;

    let items = sqlx::query_as::<_, Post>(
        "SELECT id, title, tag, created_at FROM posts
         WHERE ($1::text IS NULL OR tag = $1)
         ORDER BY created_at DESC, id DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(tag)
    .bind(i64::from(page.per_page))
    .bind(i64::from(page.page.saturating_sub(1)) * i64::from(page.per_page))
    .fetch_all(&pool)
    .await?;

    Ok(Json(Page {
        page: page.page,
        per_page: page.per_page,
        total: total as usize,
        items,
    }))
}

async fn get_post(State(pool): State<PgPool>, Path(id): Path<i64>) -> Result<Json<Post>, AppError> {
    let post =
        sqlx::query_as::<_, Post>("SELECT id, title, tag, created_at FROM posts WHERE id = $1")
            .bind(id)
            .fetch_optional(&pool)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("no post with id {id}")))?;
    Ok(Json(post))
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

async fn remove_post(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    if result.rows_affected() == 0 {
        Err(AppError::NotFound(format!("no post with id {id}")))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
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
// Helpers — setup, and this lesson's testing toolkit (Lesson 18's)
// ============================================================================

/// Connect the pool. Exits with setup instructions when there's no
/// Postgres to be found — a lesson should tell you what's missing.
async fn connect_pool() -> PgPool {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| String::from("postgres://postgres:postgres@127.0.0.1:5433/rustdemo"));

    match PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&url)
        .await
    {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("could not connect to {url}: {err}");
            eprintln!();
            eprintln!("start a Postgres (Docker):");
            eprintln!(
                "  docker run -d --name rustdemo-postgres -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo -p 5433:5432 postgres:17-alpine"
            );
            eprintln!();
            eprintln!("or point DATABASE_URL at any Postgres you have:");
            eprintln!("  PowerShell:  $env:DATABASE_URL = \"postgres://user:pass@host:5432/db\"");
            eprintln!("  bash:        export DATABASE_URL=postgres://user:pass@host:5432/db");
            std::process::exit(1);
        }
    }
}

/// Apply the embedded migrations (quiet — the tour's section 1 prints
/// the details itself).
async fn apply_migrations(pool: &PgPool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .expect("migrations should apply cleanly");
}

/// TRUNCATE ... RESTART IDENTITY: empty the table AND reset the id
/// sequence, so every run starts from the same deterministic slate.
async fn reset_slate(pool: &PgPool) {
    sqlx::query("TRUNCATE TABLE posts RESTART IDENTITY")
        .execute(pool)
        .await
        .expect("truncate should succeed");
}

/// Read a Response back as (status, body) — for showing what an
/// AppError looks like as HTTP without a router in the middle.
async fn describe(response: Response) -> (StatusCode, String) {
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// Fire ONE request at a router and read the response (Lesson 16's
/// oneshot trick, one level up).
async fn drive(app: Router, request: Request) -> (StatusCode, String) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// The workhorse: fire a request, get (status, body). Sets
/// Content-Type when there's a body — axum's Json extractor REQUIRES
/// it (Lesson 16: 415 without).
async fn hit(app: Router, method: Method, uri: &str, body: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(axum::http::header::CONTENT_TYPE, "application/json");
    }
    let request = builder
        .body(Body::from(body.unwrap_or_default().to_owned()))
        .unwrap();
    let (status, text) = drive(app, request).await;
    (status, text)
}

/// Fire a request AND print it as one line (Lesson 18's capstone
/// session, same idea).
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
