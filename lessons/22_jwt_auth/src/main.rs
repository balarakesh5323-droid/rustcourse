// ============================================================================
// Lesson 22 — JWT auth: register, login, logout, refresh, forgot password
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p jwt_auth             # the guided tour
//     cargo run -p jwt_auth -- --serve  # the real server
//
// BOTH MODES NEED POSTGRES + REDIS (the same containers as Lessons 19/21):
//
//     docker run -d --name rustdemo-postgres \
//         -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo \
//         -p 5433:5432 postgres:17-alpine
//     docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine
//
// Env vars (all optional): DATABASE_URL, REDIS_URL, JWT_SECRET.
//
// Concepts:
//   - argon2id password hashing: random salts, a deliberately SLOW kdf
//   - JWTs (jsonwebtoken 12): sign, verify, exp — and "signed != encrypted"
//   - the full flow: register / login / refresh / logout / forgot-password
//   - access token (stateless JWT, minutes) vs refresh token (stateful,
//     an opaque key in Redis, days) — and why BOTH exist
//   - refresh rotation: single-use tokens, GETDEL, replay = 401
//   - auth as an EXTRACTOR (CurrentUser) + MIDDLEWARE (require_admin) pair
//   - 401 vs 403, user-enumeration protection, hashed reset tokens
//   - Postgres for durable state (Lesson 19's pool), Redis for sessions
//     (Lesson 21's ConnectionManager)
//
// Lesson 18's capstone PRETENDED at auth with a toy header check, and
// Lesson 21's rate limiter had a `bearer_user()` toy map with an honest
// comment: "a REAL system verifies a signature here". This lesson is that
// real system — and Lesson 21's per-user budget finally gets a real
// identity to count against.
// ============================================================================

use argon2::Argon2;
use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::{
    Json, Router,
    body::Body,
    extract::{FromRequestParts, Request, State},
    http::{HeaderMap, Method, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use jsonwebtoken::{
    self, DecodingKey, EncodingKey, Header, Validation,
    decode,
    encode,
    errors::Error as JwtError,
    get_current_timestamp,
};
use redis::aio::ConnectionManager;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use std::time::Duration;
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19/20/21)

// ============================================================================
// Config
// ============================================================================

/// Every Redis key this lesson writes lives under this prefix
/// (namespacing, Lesson 20's `uploads/` idea, Lesson 21's `rl21:`):
/// `jwt22:refresh:<jti>`, `jwt22:sessions:<user_id>`.
const KEY_PREFIX: &str = "jwt22";

/// Access token lifetime: SHORT. Minutes, not days — a stateless token
/// can't be revoked, so its blast radius is capped by its clock.
const ACCESS_TTL_SECS: i64 = 15 * 60;

/// Refresh token lifetime: LONG. Days — the whole point of the pair is
/// that the durable credential is the one you CAN revoke.
const REFRESH_TTL_SECS: i64 = 7 * 24 * 60 * 60;

/// Password-reset token lifetime: short, single-use.
const RESET_TTL_SECS: i64 = 15 * 60;

fn database_url() -> String {
    std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| String::from("postgres://postgres:postgres@127.0.0.1:5433/rustdemo"))
}

fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| String::from("redis://127.0.0.1:6399"))
}

/// The HMAC signing secret. In production: a 32+ byte random value from
/// the environment or a secrets manager — NEVER a literal in the repo
/// (exercise 12). An EMPTY secret is refused outright: jsonwebtoken would
/// happily sign with it, and then anyone could forge tokens.
fn jwt_secret() -> Vec<u8> {
    match std::env::var("JWT_SECRET") {
        Ok(secret) if !secret.is_empty() => secret.into_bytes(),
        Ok(_) => {
            eprintln!("JWT_SECRET is set but EMPTY — refusing to run with an empty signing key");
            std::process::exit(1);
        }
        Err(_) => b"rustdemo-lesson22-dev-secret-not-for-production".to_vec(),
    }
}

// ============================================================================
// main — the tour, or the real server
// ============================================================================

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    println!("DATABASE_URL = {}", database_url());
    println!("REDIS_URL    = {}", redis_url());
    println!(
        "JWT_SECRET   = {}",
        if std::env::var("JWT_SECRET").is_ok() {
            "(from env)"
        } else {
            "(lesson default — set JWT_SECRET in production)"
        }
    );
    println!();

    let pool = connect_pool().await;
    let redis_url = redis_url();
    ensure_redis_is_up(&redis_url);
    let redis = connect_redis(&redis_url).await;
    ensure_schema(&pool).await;

    // The tour's slate reset (Lesson 19's TRUNCATE, Lesson 21's FLUSHDB):
    // deterministic ids on every run.
    sqlx::query("TRUNCATE users, password_resets RESTART IDENTITY")
        .execute(&pool)
        .await
        .expect("truncate");
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut redis.clone())
        .await
        .expect("flushdb");

    hashing_passwords().await;
    jwts_up_close().await;
    users_table(&pool).await;

    let state = AppState::new(pool.clone(), redis.clone());
    let app = build_app(state.clone());

    let (alice_access, alice_refresh) = register_and_login(&app).await;
    protecting_routes(&app, &pool, &alice_access).await;
    let alice_refresh_rotated = refresh_rotation(&app, &state.redis, &alice_refresh).await;
    logout_kills_sessions(&app, &alice_refresh_rotated, &alice_access).await;
    forgot_password_flow(&app).await;
    capstone(&app).await;

    println!("That's auth: hash passwords, sign SHORT-LIVED JWTs, and keep a REVOCABLE");
    println!("refresh token beside each one — the pair covers what neither does alone.");
    println!("    cargo run -p jwt_auth -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// SERVE MODE — `cargo run -p jwt_auth -- --serve`. The same router as
/// the tour, on a real socket at http://127.0.0.1:3005. Ctrl-C to stop.
async fn serve_for_real() {
    let pool = connect_pool().await;
    let redis_url = redis_url();
    ensure_redis_is_up(&redis_url);
    let redis = connect_redis(&redis_url).await;
    ensure_schema(&pool).await;
    seed_admin(&pool).await;

    let state = AppState::new(pool, redis);
    let app = build_app(state);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3005").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3005: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (JWT auth) ==");
    println!();
    println!("  POST   /register         {{\"email\": \"...\", \"password\": \"...\"}}   (201 / 400 / 409)");
    println!("  POST   /login            {{\"email\": \"...\", \"password\": \"...\"}}   -> token pair");
    println!("  POST   /refresh          {{\"refresh_token\": \"...\"}}              -> fresh pair");
    println!("  POST   /logout           {{\"refresh_token\": \"...\"}}              (idempotent)");
    println!("  POST   /forgot-password  {{\"email\": \"...\"}}                      (reset token by email in prod)");
    println!("  POST   /reset-password   {{\"token\": \"...\", \"new_password\": \"...\"}}");
    println!("  GET    /me               Authorization: Bearer <access>");
    println!("  GET    /admin/users      Authorization: Bearer <access>  (role=admin only)");
    println!();
    println!("  seeded: admin@example.com / admin-password (role: admin)");
    println!();
    println!("  try:");
    println!("    curl -X POST http://127.0.0.1:3005/register -H content-type:application/json -d '{{\"email\":\"me@example.com\",\"password\":\"correct horse battery staple\"}}'");
    println!("    curl -X POST http://127.0.0.1:3005/login -H content-type:application/json -d '{{\"email\":\"me@example.com\",\"password\":\"correct horse battery staple\"}}'");
    println!("    curl http://127.0.0.1:3005/me -H 'authorization: Bearer <access_token>'");
    println!();
    println!("serving on http://127.0.0.1:3005 — Ctrl-C to stop");

    axum::serve(listener, app.into_make_service()).await.unwrap();
}

// ============================================================================
// Section 1 — passwords: argon2id
// ============================================================================

/// WHY a slow hash: a leaked DB of `password` rows is only as safe as
/// the guess-rate per password. SHA-256 computes a BILLION times a second
/// on a GPU; argon2id is memory-hard (19 MiB here) so a GPU can barely
/// parallelize it. The PHC string format ($argon2id$v=19$m=...$salt$hash)
/// carries its own params, so you can raise the cost later and old hashes
/// still verify.
///
/// The SALT is the other half: random per password, stored inside the
/// hash. Two users with the same password get different hashes, and a
/// rainbow table has to be rebuilt per salt.
async fn hashing_passwords() {
    println!("== 1. Passwords: never store them — store a slow, salted hash ==");

    let password = "correct horse battery staple";
    let first = hash_password(password);
    let second = hash_password(password);

    println!(
        "  hash shape (PHC): {}$<salt>$<digest>",
        first.split('$').take(4).collect::<Vec<_>>().join("$")
    );
    println!(
        "  same password, two hashes differ: {} — the salt is random every time",
        first != second
    );
    println!("  verify correct password -> {}", verify_password(password, &first));
    println!("  verify wrong password   -> Err(Password: invalid password) — compared in constant time");
    println!();
    println!("argon2id is the current default: memory-hard + side-channel resistant.");
    println!("OWASP's floor is m=19MiB, t=2, p=1 — which is exactly Argon2::default().");
    println!();
}

/// Hash a password into a PHC string (salt + params + digest, all in one).
/// Panics only on impossible input (bad params/salt) — the kdf itself
/// doesn't fail on real passwords.
fn hash_password(password: &str) -> String {
    let salt = argon2::password_hash::SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("argon2id only fails on broken params/salt")
        .to_string()
}

/// Verify a password against a stored PHC string. Wrong password, corrupt
/// hash, or wrong params — all just `false`, all indistinguishable.
fn verify_password(password: &str, phc: &str) -> bool {
    let Ok(parsed) = argon2::password_hash::PasswordHash::new(phc) else {
        return false; // stored hash is corrupt — treat as a failed login
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

// ============================================================================
// Section 2 — JWTs: sign, verify, and what they are NOT
// ============================================================================

/// A JWT is `header.payload.signature`, three base64url parts:
///
///   header    {"alg":"HS256","typ":"JWT"}      — which algorithm signed it
///   payload   the CLAIMS, base64 ENCODED       — readable by ANYONE
///   signature HMAC-SHA256(header.payload, key) — the tamper-evidence
///
/// Signed, NOT encrypted: anyone can read the payload (the demo below
/// does, without any key). Put nothing in a token you wouldn't say out
/// loud. The signature answers one question: did the holder of the
/// signing secret write this, byte for byte?
async fn jwts_up_close() {
    println!("== 2. JWTs: three base64url parts — signed, NOT encrypted ==");

    let secret = jwt_secret();
    let key = EncodingKey::from_secret(&secret).expect("secret is non-empty");
    let dec_key = DecodingKey::from_secret(&secret).expect("secret is non-empty");
    let now = get_current_timestamp() as i64;
    let claims = Claims {
        sub: "1".to_string(),
        role: "user".to_string(),
        exp: now + ACCESS_TTL_SECS,
        iat: now,
    };
    let token = encode(&Header::default(), &claims, &key).expect("sign with a valid key");

    println!(
        "  signed claims: sub=1 role=user exp=now+{}s",
        ACCESS_TTL_SECS
    );
    println!(
        "  token: {} parts joined by '.' — header.payload.signature",
        token.split('.').count()
    );

    // NO key needed to read the payload — base64 is not encryption.
    let readable =
        jsonwebtoken::dangerous::insecure_decode::<Claims>(&token).expect("payload decodes");
    println!(
        "  anyone can read it (no secret): sub={} role={}",
        readable.claims.sub, readable.claims.role
    );

    // The right key verifies...
    let ok = decode::<Claims>(&token, &dec_key, &Validation::default());
    println!("  verify with the signing secret -> ok: {}", ok.is_ok());

    // ...the wrong key does NOT. The signature is over header+payload;
    // a different secret produces a different signature, mismatch, reject.
    let wrong_key = DecodingKey::from_secret(b"not the signing secret").expect("non-empty");
    let wrong = decode::<Claims>(&token, &wrong_key, &Validation::default());
    println!("  verify with the WRONG secret   -> Err({})", wrong.unwrap_err());

    // And time is a claim the verifier ENFORCES: Validation::default()
    // requires `exp` and rejects anything past it — with a 60s LEEWAY
    // for clock skew between servers, so "expired" means a full minute
    // past, not one second.
    let stale_claims = Claims {
        sub: "1".to_string(),
        role: "user".to_string(),
        exp: now - 3600,
        iat: now - 3660,
    };
    let stale = encode(&Header::default(), &stale_claims, &key).expect("sign stale");
    let expired = decode::<Claims>(&stale, &dec_key, &Validation::default());
    println!("  exp 1h in the past             -> Err({})", expired.unwrap_err());
    println!();

    // (exercise 1) Signing keys are BYTES, not strings. Uncomment and
    // read the compiler's answer:
    //     let _ = EncodingKey::from_secret("a string, not bytes");
    //
    // (exercise 2) encode() takes THREE arguments — header, claims, key.
    // Uncomment (header dropped) and read the compiler:
    //     let _ = encode(&claims, &key);
    //
    // (exercise 3) Verify with the WRONG key and unwrap the error —
    // the panic names the failure kind:
    //     let _ = decode::<Claims>(&token, &wrong_key, &Validation::default())
    //         .expect("wrong key");
    // -> panicked at ...: wrong key: Error(InvalidSignature)
    //
    // (exercise 4) The same for the expired token:
    //     let _ = decode::<Claims>(&stale, &dec_key, &Validation::default())
    //         .expect("stale");
    // -> panicked at ...: stale: Error(ExpiredSignature)

    println!();
}

// ============================================================================
// Section 3 — the users table
// ============================================================================

/// Durable state lives in Postgres (Lesson 19's pool, runtime queries —
/// no compile-time DB needed). Two tables:
///
///   users           id | email UNIQUE | password_hash | role | created_at
///   password_resets id | user_id FK   | token_hash     | expires_at | used_at
///
/// The UNIQUE constraint on email is the LAST line of validation: even
/// a race between two simultaneous /register calls can't create two
/// accounts with one address — Postgres says no (SQLSTATE 23505).
async fn users_table(pool: &PgPool) {
    println!("== 3. The users table: Postgres is the last line of validation ==");
    println!("  users:          id IDENTITY PK | email TEXT UNIQUE | password_hash TEXT");
    println!("                  role TEXT CHECK IN ('user','admin') | created_at TIMESTAMPTZ");
    println!("  password_resets: id | user_id FK ON DELETE CASCADE | token_hash TEXT");
    println!("                  expires_at BIGINT (epoch secs) | used_at BIGINT | created_at");
    println!("  (inline CREATE TABLE IF NOT EXISTS here — production uses versioned");
    println!("   migrations, Lesson 19's sqlx-migrate files)");

    let (users, resets): (i64, i64) =
        sqlx::query_as("SELECT (SELECT count(*) FROM users), (SELECT count(*) FROM password_resets)")
            .fetch_one(pool)
            .await
            .expect("count");
    println!("  rows after the slate reset: users={users} password_resets={resets}");
    println!();
    println!("section 4 proves the constraint: the second /register for alice gets a 409");
    println!("straight from Postgres — the handler never gets to decide.");
    println!();
}

/// Create the schema if missing. sqlx prepares ONE statement per call,
/// so the DDL runs as separate statements (multi-statement strings fail
/// in prepared mode).
const SCHEMA_STMTS: [&str; 3] = [
    r#"
    CREATE TABLE IF NOT EXISTS users (
        id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        email         TEXT NOT NULL UNIQUE,
        password_hash TEXT NOT NULL,
        role          TEXT NOT NULL DEFAULT 'user' CHECK (role IN ('user', 'admin')),
        created_at    TIMESTAMPTZ NOT NULL DEFAULT now()
    )"#,
    r#"
    CREATE TABLE IF NOT EXISTS password_resets (
        id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
        user_id    BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        token_hash TEXT NOT NULL,
        expires_at BIGINT NOT NULL,
        used_at    BIGINT,
        created_at TIMESTAMPTZ NOT NULL DEFAULT now()
    )"#,
    "CREATE INDEX IF NOT EXISTS password_resets_token_hash ON password_resets (token_hash)",
];

async fn ensure_schema(pool: &PgPool) {
    for stmt in SCHEMA_STMTS {
        sqlx::query(stmt)
            .execute(pool)
            .await
            .expect("create schema");
    }
}

/// Serve mode: make sure an admin account exists so /admin/users is
/// testable without a promotion step. Idempotent across runs.
async fn seed_admin(pool: &PgPool) {
    let existing: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM users WHERE email = 'admin@example.com'")
            .fetch_optional(pool)
            .await
            .expect("db query");
    if existing.is_some() {
        return;
    }
    let hash = hash_password("admin-password");
    sqlx::query("INSERT INTO users (email, password_hash, role) VALUES ('admin@example.com', $1, 'admin')")
        .bind(&hash)
        .execute(pool)
        .await
        .expect("seed admin");
    println!("  seeded admin@example.com / admin-password (role: admin)");
}

// ============================================================================
// Section 4 — register and login
// ============================================================================

/// REGISTER: validate -> argon2id hash -> INSERT. The hash never leaves
/// the server; the response carries id/email/role only.
///
/// LOGIN: fetch by email -> argon2id verify -> issue the PAIR:
///   access  a JWT, 15 minutes, stateless (section 2's signing)
///   refresh an opaque random id, 7 days, a KEY IN REDIS (section 6)
///
/// Both failure paths (unknown email, wrong password) answer with the
/// SAME 401 body — anything else turns /login into a user-enumeration
/// oracle: "is this email registered?" is information attackers want.
async fn register_and_login(app: &Router) -> (String, String) {
    println!("== 4. Register and login: hash on the way in, a token pair on the way out ==");

    let alice = json!({"email": "alice@example.com", "password": "correct horse battery staple"});
    let (_, _) = show(app.clone(), Method::POST, "/register", &[], json_body(alice.clone())).await;
    // 201 {"id":1,"email":"alice@example.com","role":"user"}

    let (_, _) = show(app.clone(), Method::POST, "/register", &[], json_body(alice)).await;
    // 409 {"error":"email already registered"} — SQLSTATE 23505 from Postgres

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/register",
        &[],
        json_body(json!({"email": "bob@example.com", "password": "short"})),
    )
    .await;
    // 400 — validation runs BEFORE argon2: hashing is deliberately
    // expensive (~50ms), don't spend it on passwords you'd reject anyway

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/register",
        &[],
        json_body(json!({"email": "bob@example.com", "password": "bob likes buckets 1"})),
    )
    .await;
    // 201 {"id":3,...} — NOT 2: the failed duplicate INSERT above still
    // consumed an identity value (sequences never roll back — Postgres
    // is not giving ids back, and that's fine: ids are not gaps-free)

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "alice@example.com", "password": "wrong password"})),
    )
    .await;
    // 401 {"error":"invalid email or password"}

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "nobody@example.com", "password": "wrong password"})),
    )
    .await;
    // 401 — the SAME body. No oracle: unknown email is indistinguishable
    // from wrong password.

    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "alice@example.com", "password": "correct horse battery staple"})),
    )
    .await;
    let access = body["access_token"].as_str().expect("access token").to_string();
    let refresh = body["refresh_token"].as_str().expect("refresh token").to_string();
    println!(
        "  alice's pair: access (JWT, {}s, stateless) + refresh (opaque, {}d, a Redis key)",
        ACCESS_TTL_SECS,
        REFRESH_TTL_SECS / 86400
    );
    println!("  the refresh token is NOT a JWT on purpose — the server must hold a");
    println!("  record of it anyway for revocation, so a self-describing token adds");
    println!("  nothing but attack surface (sections 6-7)");
    println!();

    (access, refresh)
}

// ============================================================================
// Section 5 — protecting routes: the extractor + middleware pair
// ============================================================================

/// THE EXTRACTOR: `async fn me(CurrentUser { claims }: CurrentUser)` —
/// auth becomes part of the handler's SIGNATURE. Lesson 18's capstone
/// pretended at this with a toy header check; this is the real thing:
/// verify signature + exp, hand the handler Claims{sub, role}, or the
/// request never reaches the handler at all (401).
///
/// THE MIDDLEWARE: require_admin wraps /admin/* — signature valid, but
/// role != admin -> 403. Note the difference: 401 "who are you?",
/// 403 "I know exactly who you are, and you may not pass."
async fn protecting_routes(app: &Router, pool: &PgPool, alice_access: &str) {
    println!("== 5. Protecting routes: one extractor, one middleware ==");

    let (_, _) = show(app.clone(), Method::GET, "/me", &[], Vec::new()).await;
    // 401 {"error":"missing or invalid bearer token"} — no header at all

    let (_, _) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", "Bearer not.a.jwt")],
        Vec::new(),
    )
    .await;
    // 401 — garbage never reaches a handler: the extractor rejects it

    let auth = bearer(alice_access);
    let (_, _) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", auth.as_str())],
        Vec::new(),
    )
    .await;
    // 200 {"id":1,"email":"alice@example.com","role":"user"}
    println!("  the extractor verified SIGNATURE + exp, then handed the handler Claims;");
    println!("  email came from Postgres, not the token — a JWT is a proof of identity,");
    println!("  not a database (putting everything in claims is exercise 9)");

    // carol: register her through the API, then promote with a direct
    // UPDATE (production has an admin-assigns-roles flow; the CHECK
    // constraint keeps the role column honest either way).
    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/register",
        &[],
        json_body(json!({"email": "carol@example.com", "password": "carol runs the place 1"})),
    )
    .await;
    sqlx::query("UPDATE users SET role = 'admin' WHERE email = 'carol@example.com'")
        .execute(pool)
        .await
        .expect("promote carol");
    println!("  (carol promoted via SQL — role is data, and data has constraints)");

    let (status, _) = show(
        app.clone(),
        Method::GET,
        "/admin/users",
        &[("authorization", auth.as_str())],
        Vec::new(),
    )
    .await;
    // 403 {"error":"admin only"} — signature VALID, role wrong.
    assert_eq!(status, StatusCode::FORBIDDEN); // the tour asserts its own story
    //
    // (exercise 5) Flip the expectation and run — read the assertion:
    //     assert_eq!(status, StatusCode::OK);
    // -> assertion `left == right` failed
    //      left: 403
    //     right: 200
    //
    // (exercise 6) The role lives INSIDE the token. Promote alice in
    // Postgres, then hit /admin/users with her OLD access token: what
    // happens, and what does that say about roles-in-JWTs?

    let (_, carol_body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "carol@example.com", "password": "carol runs the place 1"})),
    )
    .await;
    let carol_access = carol_body["access_token"].as_str().expect("carol access").to_string();
    let carol_auth = bearer(&carol_access);
    let (_, _) = show(
        app.clone(),
        Method::GET,
        "/admin/users",
        &[("authorization", carol_auth.as_str())],
        Vec::new(),
    )
    .await;
    // 200 [alice, bob, carol] — require_admin let her through
    println!();
}

// ============================================================================
// Section 6 — refresh rotation
// ============================================================================

/// The refresh token is `jwt22:refresh:<jti>` -> user_id in Redis, with
/// a 7-day TTL. Rotation: every /refresh CONSUMES the presented token
/// (GETDEL — read AND delete in one atomic step) and issues a new one.
///
/// Why that matters: a stolen refresh token is useful exactly once. The
/// real user's next refresh fails, they log in again, and the theft is
/// visible. Replay the SAME token twice and the second call 401s —
/// that's the detection.
async fn refresh_rotation(app: &Router, redis: &ConnectionManager, first_refresh: &str) -> String {
    println!("== 6. Refresh tokens: opaque, single-use, rotatable ==");
    println!("  access tokens are stateless — once signed, the server CANNOT take one");
    println!("  back before exp. Refresh tokens are the counterweight: a credential");
    println!("  the server holds a RECORD of, so it can revoke it.");

    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": first_refresh})),
    )
    .await;
    // 200 — a FRESH pair: new access token + new refresh token
    let second = body["refresh_token"].as_str().expect("refresh token").to_string();
    println!("  rotation: R1 was CONSUMED — GETDEL read-and-deleted it atomically,");
    println!("  so two simultaneous replays can't BOTH get a fresh pair");

    let (replay_status, _) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": first_refresh})),
    )
    .await;
    // 401 {"error":"refresh token invalid or expired"} — replay dies
    assert_eq!(replay_status, StatusCode::UNAUTHORIZED); // the tour asserts its own story
    //
    // (exercise 7) Flip the expectation and run — read the assertion:
    //     assert_eq!(replay_status, StatusCode::OK);
    // -> assertion `left == right` failed
    //      left: 401
    //     right: 200
    println!("  (a thief who replayed R1 gets the same 401 the real user's replay got —");
    println!("   production treats THAT as theft-in-progress and revokes the whole");
    println!("   token family so the real user is forced to re-login; exercise 11)");

    let ttl: i64 = redis::cmd("TTL")
        .arg(refresh_key(&second))
        .query_async(&mut redis.clone())
        .await
        .expect("ttl");
    println!("  R2 sits in Redis with TTL {}s — expiry is free, no cleanup job", ttl);
    println!();

    second
}

// ============================================================================
// Section 7 — logout
// ============================================================================

/// Logout = revoke the refresh token (DEL + SREM from the user's session
/// set). Idempotent: an unknown token gets the same 200 — the response
/// must not reveal whether a token existed.
///
/// And the honest caveat, demonstrated live below: the ACCESS token the
/// client already holds STILL verifies. Stateless tokens can't be
/// recalled. The exposure window is at most ACCESS_TTL; a denylist of
/// revoked jtis is the kill switch (exercise 10).
async fn logout_kills_sessions(app: &Router, refresh: &str, access: &str) {
    println!("== 7. Logout: revoke the refresh token — and accept the tradeoff ==");

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/logout",
        &[],
        json_body(json!({"refresh_token": refresh})),
    )
    .await;
    // 200 {"message":"logged out"} — idempotent, no leakage about unknown tokens

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": refresh})),
    )
    .await;
    // 401 — the session is over: the next refresh dies

    let auth = bearer(access);
    let (status, _) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", auth.as_str())],
        Vec::new(),
    )
    .await;
    // 200 — WAIT. The OLD access token still works!
    assert_eq!(status, StatusCode::OK); // the tour asserts its own story
    println!("  that 200 IS the lesson: stateless JWTs can't be recalled. The exposure");
    println!(
        "  window is at most one ACCESS_TTL ({}s). A denylist (Redis set of",
        ACCESS_TTL_SECS
    );
    println!("  revoked jtis, checked by the extractor) is the kill switch — exercise 10.");
    println!();
}

// ============================================================================
// Section 8 — forgot password
// ============================================================================

/// The flow, and every place it leaks if done lazily:
///
///   1. POST /forgot-password -> ALWAYS 200, same body whether or not
///      the email exists (enumeration protection, section 4's rule).
///   2. A random 32-byte token is generated; the DB stores its
///      SHA-256, never the token — a stolen DB leaks no usable reset
///      links (the same argument as hashing passwords, section 1).
///   3. The token goes out by EMAIL. This demo returns it in the
///      response because there's no mail server — marked loudly.
///   4. POST /reset-password: look up by hash, check expiry + unused,
///      set the new password, mark used_at (single use), and revoke
///      EVERY refresh token for the user — a password reset is also a
///      panic button: logged out everywhere.
async fn forgot_password_flow(app: &Router) {
    println!("== 8. Forgot password: hash the token, spend it once, kill every session ==");

    // alice logs in first, so the section can prove the reset kills her
    // live session at the end.
    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "alice@example.com", "password": "correct horse battery staple"})),
    )
    .await;
    let live_refresh = body["refresh_token"].as_str().expect("refresh token").to_string();

    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/forgot-password",
        &[],
        json_body(json!({"email": "alice@example.com"})),
    )
    .await;
    // 200 {"message":"if that email is registered, a reset link is on its way",
    //      "reset_token":"<64 hex>"}
    let reset_token = body["reset_token"].as_str().expect("reset token").to_string();
    println!("  DEMO ONLY: reset_token rides along in the response because there is no");
    println!("  mail server here. Production: it goes out by EMAIL, the response says");
    println!("  only the message above — and the DB stores sha256(token), never the");
    println!("  token itself (a stolen DB leaks no usable reset links)");

    let (_, nobody_body) = show(
        app.clone(),
        Method::POST,
        "/forgot-password",
        &[],
        json_body(json!({"email": "nobody@example.com"})),
    )
    .await;
    // 200, same message — and NO reset_token field (the assertion proves
    // it: /forgot-password is not an enumeration oracle either)
    assert!(nobody_body.get("reset_token").is_none());

    let reset_body = json!({"token": reset_token, "new_password": "a brand new battery staple"});
    let (_, _) = show(app.clone(), Method::POST, "/reset-password", &[], json_body(reset_body.clone())).await;
    // 200 {"message":"password updated — every session revoked"}

    let (reuse_status, _) = show(app.clone(), Method::POST, "/reset-password", &[], json_body(reset_body)).await;
    // 400 {"error":"invalid or expired reset token"} — single use: used_at is set
    assert_eq!(reuse_status, StatusCode::BAD_REQUEST); // the tour asserts its own story
    //
    // (exercise 8) Flip the expectation and run — read the assertion:
    //     assert_eq!(reuse_status, StatusCode::OK);
    // -> assertion `left == right` failed
    //      left: 400
    //     right: 200

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "alice@example.com", "password": "correct horse battery staple"})),
    )
    .await;
    // 401 — the old password is dead

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "alice@example.com", "password": "a brand new battery staple"})),
    )
    .await;
    // 200 — the new one works

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": live_refresh})),
    )
    .await;
    // 401 — the password change revoked EVERY refresh token alice had:
    println!("  logged out everywhere — the reset killed her live session too");
    println!();
}

// ============================================================================
// Section 9 — capstone: the whole surface in one transcript
// ============================================================================

/// The route table, then one user's whole life in one breath:
/// register -> login -> /me -> refresh -> logout -> refresh dies.
/// This exact router is what `-- --serve` puts on :3005.
async fn capstone(app: &Router) {
    println!("== 9. Capstone: the whole auth surface, one transcript ==");
    println!("  POST   /register         create an account (argon2id hash, UNIQUE email)");
    println!("  POST   /login            verify password -> {{ access_token, refresh_token }}");
    println!("  POST   /refresh          rotate: spent refresh in, fresh pair out");
    println!("  POST   /logout           revoke one refresh token (idempotent)");
    println!("  POST   /forgot-password  issue a single-use reset token (by email in prod)");
    println!("  POST   /reset-password   spend the token, set a new password, kill all sessions");
    println!("  GET    /me               CurrentUser extractor (401 without a valid Bearer)");
    println!("  GET    /admin/users      require_admin middleware (403 without role=admin)");
    println!();

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/register",
        &[],
        json_body(json!({"email": "dave@example.com", "password": "dave joins late 123"})),
    )
    .await;
    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"email": "dave@example.com", "password": "dave joins late 123"})),
    )
    .await;
    let access = body["access_token"].as_str().expect("access").to_string();
    let refresh = body["refresh_token"].as_str().expect("refresh").to_string();

    let auth = bearer(&access);
    let (_, _) = show(app.clone(), Method::GET, "/me", &[("authorization", auth.as_str())], Vec::new()).await;

    let (_, body) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": refresh})),
    )
    .await;
    let rotated = body["refresh_token"].as_str().expect("refresh").to_string();

    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/logout",
        &[],
        json_body(json!({"refresh_token": rotated})),
    )
    .await;
    let (_, _) = show(
        app.clone(),
        Method::POST,
        "/refresh",
        &[],
        json_body(json!({"refresh_token": rotated})),
    )
    .await;
    // 401 — logged out for good (until the next /login)

    println!();
    println!("  the same router, on a real socket: cargo run -p jwt_auth -- --serve");
    println!();
}

// ============================================================================
// The API — state, handlers, extractor, middleware
// ============================================================================

/// Shared state: the pool (Lesson 19), the Redis manager (Lesson 21),
/// and the JWT keys. Clone — axum State material.
#[derive(Clone)]
struct AppState {
    pool: PgPool,
    redis: ConnectionManager,
    enc_key: EncodingKey,
    dec_key: DecodingKey,
    validation: Validation,
}

impl AppState {
    fn new(pool: PgPool, redis: ConnectionManager) -> Self {
        let secret = jwt_secret();
        Self {
            pool,
            redis,
            enc_key: EncodingKey::from_secret(&secret).expect("JWT_SECRET is non-empty"),
            dec_key: DecodingKey::from_secret(&secret).expect("JWT_SECRET is non-empty"),
            // Validation::default() = HS256 ONLY + exp required. Pinning
            // the algorithm list is what kills "alg confusion" attacks
            // (a token claiming alg=none, or a public-key downgrade).
            validation: Validation::default(),
        }
    }
}

/// The JWT payload. sub = user id; role feeds the admin gate. exp/iat
/// are enforced by the validator — a token without exp is rejected
/// outright (Validation::default() requires it).
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    role: String,
    exp: i64,
    iat: i64,
}

/// The user row login needs: id (for the tokens), the hash (to verify),
/// role (for the gate). No email — the lookup key, never a payload field.
#[derive(sqlx::FromRow)]
struct User {
    id: i64,
    password_hash: String,
    role: String,
}

/// The public user shape — what APIs are allowed to say.
#[derive(sqlx::FromRow, Serialize)]
struct UserOut {
    id: i64,
    email: String,
    role: String,
}

#[derive(Deserialize)]
struct RegisterRequest {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct RefreshRequest {
    refresh_token: String,
}

#[derive(Deserialize)]
struct LogoutRequest {
    refresh_token: String,
}

#[derive(Deserialize)]
struct ForgotRequest {
    email: String,
}

#[derive(Deserialize)]
struct ResetRequest {
    token: String,
    new_password: String,
}

/// The login payload: the pair. token_type + expires_in are OAuth2
/// conventions — clients know what to do with them.
#[derive(Serialize)]
struct TokenPair {
    access_token: String,
    refresh_token: String,
    token_type: &'static str,
    expires_in: i64,
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The error shape, built in one place (the field is a String — a JSON
/// body owns its strings).
fn error_response(status: StatusCode, error: &str) -> Response {
    (status, Json(ErrorBody { error: error.to_string() })).into_response()
}

#[derive(Serialize)]
struct MessageResponse {
    message: String,
}

#[derive(Serialize)]
struct ForgotResponse {
    message: String,
    /// DEMO ONLY — see forgot_password(). Production: skip_serializing
    /// always (the field would be an account-existence oracle).
    #[serde(skip_serializing_if = "Option::is_none")]
    reset_token: Option<String>,
}

/// POST /register — validate, hash, INSERT. 201 / 400 / 409.
async fn register(State(state): State<AppState>, Json(body): Json<RegisterRequest>) -> Response {
    if body.email.trim().is_empty() || !body.email.contains('@') {
        return error_response(StatusCode::BAD_REQUEST, "email looks invalid");
    }
    if body.password.len() < 8 {
        return error_response(StatusCode::BAD_REQUEST, "password must be at least 8 characters");
    }

    let hash = hash_password(&body.password);
    let result = sqlx::query("INSERT INTO users (email, password_hash) VALUES ($1, $2) RETURNING id")
        .bind(&body.email)
        .bind(&hash)
        .fetch_one(&state.pool)
        .await;

    match result {
        Ok(row) => {
            let id: i64 = row.get("id");
            (
                StatusCode::CREATED,
                Json(UserOut {
                    id,
                    email: body.email,
                    role: "user".to_string(),
                }),
            )
                .into_response()
        }
        Err(sqlx::Error::Database(db)) if db.code().as_deref() == Some("23505") => {
            // UNIQUE violation — Postgres said no, not us. Even a race
            // between two simultaneous /register calls can't create two
            // accounts with one email (section 3).
            error_response(StatusCode::CONFLICT, "email already registered")
        }
        Err(err) => {
            eprintln!("register failed: {err}");
            error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
        }
    }
}

/// POST /login — verify, then issue the pair. One 401 body for every
/// failure (no enumeration oracle).
async fn login(State(state): State<AppState>, Json(body): Json<LoginRequest>) -> Response {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, password_hash, role FROM users WHERE email = $1",
    )
    .bind(&body.email)
    .fetch_optional(&state.pool)
    .await
    .expect("db query");

    let Some(user) = user.filter(|u| verify_password(&body.password, &u.password_hash)) else {
        return error_response(StatusCode::UNAUTHORIZED, "invalid email or password");
    };

    let access = issue_access(&state, user.id, &user.role).expect("signing with a valid key");
    let refresh = issue_refresh(&state, user.id).await;
    (
        StatusCode::OK,
        Json(TokenPair {
            access_token: access,
            refresh_token: refresh,
            token_type: "Bearer",
            expires_in: ACCESS_TTL_SECS,
        }),
    )
        .into_response()
}

/// POST /refresh — consume the presented token, issue a fresh pair.
/// The role comes from Postgres, NOT from any old token: a user demoted
/// since their last login gets the new (lower) role on their next
/// access token automatically.
async fn refresh(State(state): State<AppState>, Json(body): Json<RefreshRequest>) -> Response {
    let Some(user_id) = consume_refresh(&state, &body.refresh_token).await else {
        return error_response(StatusCode::UNAUTHORIZED, "refresh token invalid or expired");
    };

    let role: Option<String> = sqlx::query_scalar("SELECT role FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await
        .expect("db query");
    let Some(role) = role else {
        // valid refresh token, gone user — the account was deleted
        return error_response(StatusCode::UNAUTHORIZED, "user no longer exists");
    };

    match issue_access(&state, user_id, &role) {
        Ok(access) => {
            let fresh = issue_refresh(&state, user_id).await;
            (
                StatusCode::OK,
                Json(TokenPair {
                    access_token: access,
                    refresh_token: fresh,
                    token_type: "Bearer",
                    expires_in: ACCESS_TTL_SECS,
                }),
            )
                .into_response()
        }
        Err(err) => {
            eprintln!("refresh signing failed: {err}");
            error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
        }
    }
}

/// POST /logout — revoke one refresh token. Idempotent: unknown tokens
/// get the same 200 (no leakage about what exists).
async fn logout(State(state): State<AppState>, Json(body): Json<LogoutRequest>) -> Response {
    revoke_refresh(&state, &body.refresh_token).await;
    (
        StatusCode::OK,
        Json(MessageResponse { message: "logged out".into() }),
    )
        .into_response()
}

/// POST /forgot-password — ALWAYS 200 with the same body (enumeration
/// protection). If the email exists, a reset token is created and (in
/// this demo — loudly marked) returned.
async fn forgot_password(State(state): State<AppState>, Json(body): Json<ForgotRequest>) -> Response {
    let user_id: Option<(i64,)> = sqlx::query_as("SELECT id FROM users WHERE email = $1")
        .bind(&body.email)
        .fetch_optional(&state.pool)
        .await
        .expect("db query");

    let Some((user_id,)) = user_id else {
        return (
            StatusCode::OK,
            Json(ForgotResponse {
                message: "if that email is registered, a reset link is on its way".into(),
                reset_token: None,
            }),
        )
            .into_response();
    };

    let token = random_hex(32);
    sqlx::query("INSERT INTO password_resets (user_id, token_hash, expires_at) VALUES ($1, $2, $3)")
        .bind(user_id)
        .bind(sha256_hex(&token))
        .bind(get_current_timestamp() as i64 + RESET_TTL_SECS)
        .execute(&state.pool)
        .await
        .expect("insert reset token");

    (
        StatusCode::OK,
        Json(ForgotResponse {
            message: "if that email is registered, a reset link is on its way".into(),
            // DEMO ONLY — there's no mail server here. Production: None,
            // always. See section 8.
            reset_token: Some(token),
        }),
    )
        .into_response()
}

/// POST /reset-password — look the token up BY HASH, check expiry and
/// used_at, set the new password, mark used (single use), and revoke
/// every refresh token for the user (logged out everywhere).
async fn reset_password(State(state): State<AppState>, Json(body): Json<ResetRequest>) -> Response {
    if body.new_password.len() < 8 {
        return error_response(StatusCode::BAD_REQUEST, "password must be at least 8 characters");
    }

    #[derive(sqlx::FromRow)]
    struct ResetRow {
        user_id: i64,
        expires_at: i64,
        used_at: Option<i64>,
    }

    let row: Option<ResetRow> = sqlx::query_as(
        "SELECT user_id, expires_at, used_at FROM password_resets WHERE token_hash = $1",
    )
    .bind(sha256_hex(&body.token))
    .fetch_optional(&state.pool)
    .await
    .expect("db query");

    // One body for every failure — unknown, spent, or expired token.
    let invalid = || error_response(StatusCode::BAD_REQUEST, "invalid or expired reset token");

    let Some(row) = row else { return invalid(); };
    if row.used_at.is_some() {
        return invalid();
    }
    if row.expires_at < get_current_timestamp() as i64 {
        return invalid();
    }

    let new_hash = hash_password(&body.new_password);
    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(&new_hash)
        .bind(row.user_id)
        .execute(&state.pool)
        .await
        .expect("update password");
    sqlx::query("UPDATE password_resets SET used_at = $1 WHERE token_hash = $2")
        .bind(get_current_timestamp() as i64)
        .bind(sha256_hex(&body.token))
        .execute(&state.pool)
        .await
        .expect("mark reset used");

    // The panic button: every session for this user dies.
    revoke_all_sessions(&state, row.user_id).await;

    (
        StatusCode::OK,
        Json(MessageResponse { message: "password updated — every session revoked".into() }),
    )
        .into_response()
}

/// GET /me — the protected route. The CurrentUser extractor ran FIRST:
/// no valid Bearer token, no handler execution.
async fn me(State(state): State<AppState>, CurrentUser { claims }: CurrentUser) -> Response {
    let user_id: i64 = claims.sub.parse().unwrap_or_default();
    let user = sqlx::query_as::<_, UserOut>("SELECT id, email, role FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&state.pool)
        .await
        .expect("db query");

    match user {
        Some(user) => Json(user).into_response(),
        // Valid token, gone user: a deleted account keeps working until
        // its token expires — the denylist exercise (10) closes that.
        None => error_response(StatusCode::UNAUTHORIZED, "user no longer exists"),
    }
}

/// GET /admin/users — behind require_admin.
async fn list_users(State(state): State<AppState>) -> Json<Vec<UserOut>> {
    let users = sqlx::query_as::<_, UserOut>("SELECT id, email, role FROM users ORDER BY id")
        .fetch_all(&state.pool)
        .await
        .expect("db query");
    Json(users)
}

/// Build the router. One place, both modes (tour oneshots + serve).
fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/forgot-password", post(forgot_password))
        .route("/reset-password", post(reset_password))
        .route("/me", get(me))
        .route(
            "/admin/users",
            // per-route .layer: the middleware wraps THIS route only
            // (Lesson 21's route_layer wraps everything registered
            // before it — one word, different blast radius)
            get(list_users).layer(middleware::from_fn_with_state(state.clone(), require_admin)),
        )
        .with_state(state)
}

// ============================================================================
// Auth plumbing — authenticate, the extractor, the middleware
// ============================================================================

/// The 401 body. ONE shape for every auth failure — missing, garbage,
/// expired, wrong signature: all indistinguishable (no oracle).
struct AuthFailed;

impl IntoResponse for AuthFailed {
    fn into_response(self) -> Response {
        error_response(StatusCode::UNAUTHORIZED, "missing or invalid bearer token")
    }
}

/// Extract the Bearer token from the Authorization header.
fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
}

/// Verify a Bearer token -> Claims. ONE verification path, shared by
/// the extractor and the middleware — no drift between them.
fn authenticate(state: &AppState, headers: &HeaderMap) -> Result<Claims, AuthFailed> {
    let token = bearer_token(headers).ok_or(AuthFailed)?;
    decode::<Claims>(token, &state.dec_key, &state.validation)
        .map(|data| data.claims)
        .map_err(|_| AuthFailed) // never leak WHY it failed — one 401 body
}

/// THE EXTRACTOR. `async fn me(CurrentUser { claims }: CurrentUser)` —
/// auth as part of the handler's signature.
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

/// THE MIDDLEWARE: role gate for /admin/*. 401 = "who are you?",
/// 403 = "I know who you are — you may not pass."
async fn require_admin(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    match authenticate(&state, &parts.headers) {
        Ok(claims) if claims.role == "admin" => next.run(Request::from_parts(parts, body)).await,
        Ok(_) => error_response(StatusCode::FORBIDDEN, "admin only"),
        Err(_) => AuthFailed.into_response(),
    }
}

// ============================================================================
// Token plumbing — JWT issue, Redis refresh lifecycle
// ============================================================================

/// Issue an access token: sign Claims{sub, role, exp, iat} with HS256.
fn issue_access(state: &AppState, user_id: i64, role: &str) -> Result<String, JwtError> {
    let now = get_current_timestamp() as i64;
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        exp: now + ACCESS_TTL_SECS,
        iat: now,
    };
    encode(&Header::default(), &claims, &state.enc_key)
}

fn refresh_key(jti: &str) -> String {
    format!("{KEY_PREFIX}:refresh:{jti}")
}

fn session_set_key(user_id: i64) -> String {
    format!("{KEY_PREFIX}:sessions:{user_id}")
}

/// Issue a refresh token: a random 32-byte hex id, stored as
/// `jwt22:refresh:<jti>` -> user_id with a 7-day TTL, plus a membership
/// in the user's session SET (`jwt22:sessions:<uid>`) so revoking ALL
/// of a user's tokens (password reset) is one SMEMBERS + DELs.
async fn issue_refresh(state: &AppState, user_id: i64) -> String {
    let jti = random_hex(32);
    let _: () = redis::cmd("SET")
        .arg(refresh_key(&jti))
        .arg(user_id.to_string())
        .arg("EX")
        .arg(REFRESH_TTL_SECS)
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis is up (pre-checked)");
    let set = session_set_key(user_id);
    let _: () = redis::cmd("SADD")
        .arg(&set)
        .arg(&jti)
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    let _: () = redis::cmd("EXPIRE")
        .arg(&set)
        .arg(REFRESH_TTL_SECS)
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    jti
}

/// Consume a refresh token (rotation): GETDEL reads AND deletes in one
/// atomic step — two concurrent replays can't BOTH get the token.
/// Returns the user_id, or None (unknown / expired / already spent).
async fn consume_refresh(state: &AppState, jti: &str) -> Option<i64> {
    let user_id: Option<String> = redis::cmd("GETDEL")
        .arg(refresh_key(jti))
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    let user_id = user_id.and_then(|value| value.parse::<i64>().ok())?;
    let _: () = redis::cmd("SREM")
        .arg(session_set_key(user_id))
        .arg(jti)
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    Some(user_id)
}

/// Revoke ONE refresh token (logout). Unknown token: silently fine —
/// logout is idempotent and reveals nothing.
async fn revoke_refresh(state: &AppState, jti: &str) {
    let user_id: Option<String> = redis::cmd("GET")
        .arg(refresh_key(jti))
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    if let Some(value) = user_id
        && let Ok(user_id) = value.parse::<i64>()
    {
        let _: () = redis::cmd("DEL")
            .arg(refresh_key(jti))
            .query_async(&mut state.redis.clone())
            .await
            .expect("redis");
        let _: () = redis::cmd("SREM")
            .arg(session_set_key(user_id))
            .arg(jti)
            .query_async(&mut state.redis.clone())
            .await
            .expect("redis");
    }
}

/// Revoke EVERY refresh token for a user (password reset = logged out
/// everywhere). The session set makes this O(their sessions), not
/// O(all keys).
async fn revoke_all_sessions(state: &AppState, user_id: i64) {
    let set = session_set_key(user_id);
    let jtis: Vec<String> = redis::cmd("SMEMBERS")
        .arg(&set)
        .query_async(&mut state.redis.clone())
        .await
        .expect("redis");
    for jti in &jtis {
        let _: () = redis::cmd("DEL")
            .arg(refresh_key(jti))
            .query_async(&mut state.redis.clone())
            .await
            .expect("redis");
    }
    if !jtis.is_empty() {
        let _: () = redis::cmd("DEL")
            .arg(&set)
            .query_async(&mut state.redis.clone())
            .await
            .expect("redis");
    }
}

// ============================================================================
// Helpers — config, connections, hashing, tokens, the testing harness
// ============================================================================

/// One env var or the lesson default (Lesson 19's pattern).
async fn connect_pool() -> PgPool {
    let url = database_url();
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

/// "redis://127.0.0.1:6399" -> "127.0.0.1:6399" (Lesson 21's pattern)
fn host_port_from_url(url: &str) -> String {
    let without_scheme = url
        .trim_start_matches("redis://")
        .trim_start_matches("rediss://");
    let without_auth = match without_scheme.find('@') {
        Some(at) => &without_scheme[at + 1..],
        None => without_scheme,
    };
    without_auth
        .split('/')
        .next()
        .unwrap_or(without_auth)
        .to_string()
}

fn server_is_up(host_port: &str) -> bool {
    use std::net::ToSocketAddrs;

    host_port
        .to_socket_addrs()
        .ok()
        .and_then(|mut addrs| addrs.next())
        .map(|addr| std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok())
        .unwrap_or(false)
}

/// A lesson should tell you what's missing, not stack-trace at you
/// (Lessons 19/21's pattern).
fn ensure_redis_is_up(redis_url: &str) {
    let host_port = host_port_from_url(redis_url);
    if server_is_up(&host_port) {
        return;
    }

    eprintln!("nothing is listening on {host_port} — this lesson needs a Redis (refresh tokens live there).");
    eprintln!();
    eprintln!("start Redis (Docker):");
    eprintln!("  docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine");
    eprintln!();
    eprintln!("or point the lesson at any Redis:");
    eprintln!("  PowerShell:  $env:REDIS_URL = \"redis://host:6379\"");
    eprintln!("  bash:        export REDIS_URL=redis://host:6379");
    std::process::exit(1);
}

/// Client::open + ConnectionManager (Lesson 21's two-level shape).
async fn connect_redis(redis_url: &str) -> ConnectionManager {
    let client = redis::Client::open(redis_url).expect("REDIS_URL is a valid redis:// URL");
    ConnectionManager::new(client)
        .await
        .expect("connected to Redis (the pre-check said it was up)")
}

/// Random hex from the OS CSPRNG (argon2's password-hash crate already
/// brings rand_core along — no extra dependency). 32 bytes -> 64 chars.
fn random_hex(byte_len: usize) -> String {
    let mut bytes = vec![0u8; byte_len];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// SHA-256, hex. For reset tokens: they're high-entropy random values,
/// so a FAST hash is the right tool (the token itself is the secret —
/// unlike passwords, there's nothing to brute-force). Storing the hash
/// means a stolen DB leaks no usable reset links.
fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

fn json_body(value: Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// Fire ONE request at a router and read the response (the oneshot
/// trick from Lessons 18/19/20/21 — tower::ServiceExt, no TCP needed).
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

/// Fire a request AND print it as one line (Lesson 19's capstone
/// session, same idea). Returns (status, parsed JSON — Null if none)
/// so the tour can pull tokens out of responses and carry them forward.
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
        "  {:<6} {:<17} -> {} {}",
        method.as_str(),
        uri,
        status,
        shown
    );
    (status, parsed)
}
