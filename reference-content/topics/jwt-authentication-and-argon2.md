---
id: jwt-authentication-and-argon2
title: JWT Authentication, Refresh Rotation & Argon2id
shortDescription: Argon2id password hashing, HS256 JWTs (`jsonwebtoken`), `CurrentUser` `FromRequestParts` extractor, Redis `GETDEL` rotation, and password resets.
category: rust-backend-development
difficulty: advanced
tags:
  - jwt
  - auth
  - argon2
  - redis
  - sha256
  - FromRequestParts
aliases:
  - JWT validation
  - refresh token rotation
  - password hashing
prerequisites:
  - postgresql-and-sqlx-crud
  - redis-rate-limiting-and-lua
  - axum-middleware-and-extractors
related:
  - rbac-authorization
  - multi-tenancy-architecture
projects:
  - 22_jwt_auth
lastUpdated: "2026-12-17"
officialDocs:
  - title: jsonwebtoken Crate Docs
    url: https://docs.rs/jsonwebtoken/latest/jsonwebtoken/
  - title: argon2 Crate Docs
    url: https://docs.rs/argon2/latest/argon2/
---

## 1. What Is It?

**Quick Explanation:** Production authentication pairs slow, salted **Argon2id** password hashing with a **hybrid token architecture**: short-lived stateless **HS256 JWT** access tokens (`15 min`) verified via `CurrentUser` (`FromRequestParts`), and revocable opaque **refresh tokens** stored in Redis and rotated atomically via `GETDEL`.

**Deep Dive:** Pure stateless JWTs cannot be revoked before expiry, while pure database sessions add a DB hit on every request. Hybrid auth keeps API requests fast (local signature + `exp` verification in `authenticate()`), while `/refresh` consumes the single-use refresh token via Redis `GETDEL` + `SREM` and tracks per-user session IDs in a Redis `SET` so `/logout` or `/reset-password` can revoke all active sessions immediately.

## 2. Why Does Rust Provide It?

Type-safe `Claims` deserialization, `argon2` memory-hard hashing, `sha2` digesting for reset tokens, and Axum's `FromRequestParts` extractor make authentication declarative and impossible to accidentally skip on protected handlers.

## 3. When Should I Use It?

- Any user-facing API requiring login, logout, session revocation, and password reset.
- **`CurrentUser` extractor:** On all authenticated endpoints (`GET /me`).
- **Argon2id:** Always for user passwords (never SHA-256 or MD5 for passwords).
- **SHA-256:** For high-entropy random tokens (password reset tokens, API keys) before DB storage.

## 4. When Should I Avoid It?

- Avoid putting mutable permissions or secrets inside long-lived JWTs—keep access tokens short-lived or check dynamic RBAC state on the server.
- Avoid running Argon2id directly on Tokio async worker threads in production.

## 5. Basic Syntax

```rust
let salt = SaltString::generate(&mut OsRng);
let hash = Argon2::default()
    .hash_password(password.as_bytes(), &salt)?
    .to_string();

let claims = decode::<Claims>(token, &state.dec_key, &state.validation)?.claims;
```

## 6. Detailed Syntax

- **Shared `authenticate` function:** Power both `FromRequestParts<AppState> for CurrentUser` and `require_admin` middleware from one `authenticate(state, headers) -> Result<Claims, AuthFailed>` helper.
- **Anti-enumeration:** Return identical `401` messages (`"invalid credentials"` / `"authentication required"`) regardless of whether an email exists, a signature failed, or a token expired.

## 7. Practical Examples

### [Repository Excerpt] `CurrentUser`, `require_admin` & Atomic `GETDEL` Rotation (`lessons/22_jwt_auth/src/main.rs#L1368-L1403, L1462-L1476`)

```rust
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

async fn require_admin(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    match authenticate(&state, &parts.headers) {
        Ok(claims) if claims.role == "admin" => next.run(Request::from_parts(parts, body)).await,
        Ok(_) => error_response(StatusCode::FORBIDDEN, "admin only"),
        Err(_) => AuthFailed.into_response(),
    }
}
```

## 8. Line-by-Line Explanation

1. `authenticate(state, &parts.headers)?` — Extracts `Bearer <token>`, verifies HS256 signature and `exp`, and collapses all JWT failure modes into `AuthFailed` (`401`).
2. `redis::cmd("GETDEL")` — Atomically reads and deletes the refresh token in one Redis command, preventing concurrent double-spend of a refresh token.

## 9. Common Mistakes

- **Dev fallback `JWT_SECRET` (`22_jwt_auth/src/main.rs:98-107`):** Falling back to a hardcoded string when `JWT_SECRET` is unset is convenient in demos, but fatal in production—fail startup if `JWT_SECRET` is missing in release/serve mode!
- **Argon2id on Tokio worker threads:** Password hashing takes ~50ms of CPU time; run `hash_password` / `verify_password` inside `tokio::task::spawn_blocking`.
- **`.expect("db query")` / `.expect("redis")` in handlers (`src/main.rs:1124-1525`):** Panics the task on transient DB/Redis outages instead of returning `AppError` (HTTP 500).
- **TOCTOU in `reset_password` (`src/main.rs:1252-1286`):** Checking `used_at` in Rust before issuing `UPDATE` allows two concurrent requests with the same token to succeed; use `UPDATE password_resets SET used_at = now() WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now() RETURNING user_id` inside a SQLx transaction!
- **Silent `.unwrap_or_default()` on `claims.sub` (`src/main.rs:1298`):** Parse `claims.sub.parse::<i64>()` with `?` / `401` rather than defaulting to user ID `0`.

## 10. Compiler Errors and Solutions

- **`jsonwebtoken` missing crypto provider**: Enable `features = ["rust_crypto"]` (as in Lesson 22 `Cargo.toml`).
- **`FromRequestParts` lifetime errors**: Use Axum 0.8's native `async fn from_request_parts(...)` signature without manual lifetimes.

## 11. Best Practices

- Normalize emails (`trim().to_ascii_lowercase()`) on both `/register` and `/login`.
- Offload Argon2id to `tokio::task::spawn_blocking`.
- Never return `reset_token` in `/forgot-password` HTTP responses outside local demos—deliver via email/out-of-band channel.

## 12. Performance Considerations

- `jsonwebtoken` validation is sub-microsecond; Argon2id is intentionally slow (50ms+)—using `spawn_blocking` prevents starving async I/O workers under login bursts.

## 13. Security Considerations

- Enforce minimum password length/entropy, require `JWT_SECRET` (>= 32 random bytes) from environment/secrets manager, use atomic SQL `WHERE used_at IS NULL` updates for reset tokens, and rate-limit `/login` and `/forgot-password`.

## 14. Production-Quality Usage

- **Beginner-friendly:** Plain `JWT_SECRET` default, `.expect("db")`, and inline Argon2 calls.
- **Idiomatic:** `CurrentUser` (`FromRequestParts`) + `GETDEL` Redis rotation + uniform 401 responses.
- **Production-ready:** Required env `JWT_SECRET`, `spawn_blocking` Argon2id, `Result<_, AppError>` error mapping (zero `.expect` in handlers), transactional `WHERE used_at IS NULL RETURNING`, and email normalization.

## 15. Related Topics

- [RBAC Authorization](/topics/rbac-authorization)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)
- [Axum Middleware & Extractors](/topics/axum-middleware-and-extractors)

## 16. Official Rust Documentation

- [jsonwebtoken Crate Docs](https://docs.rs/jsonwebtoken/latest/jsonwebtoken/)
- [OWASP Password Storage Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html)
