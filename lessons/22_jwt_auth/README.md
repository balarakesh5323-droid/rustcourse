# Lesson 22 — JWT auth: register, login, logout, refresh, forgot password

Lesson 18's capstone PRETENDED at auth with a toy header check, and
Lesson 21's rate limiter carried a `bearer_user()` toy map with an
honest comment: "a REAL system verifies a signature here". This lesson
is that real system: passwords hashed with argon2id, a SHORT-LIVED
stateless access JWT beside a LONG-LIVED revocable refresh token in
Redis, rotation with replay detection, a forgot-password flow built on
hashed single-use tokens — and auth delivered as an extractor +
middleware pair, the shape every real API runs. Two modes, like
Lessons 19/21: the guided tour by default, or `--serve` for the same
API on `http://127.0.0.1:3005` for real. Both need Postgres + Redis
(the same containers as Lessons 19/21).

## Concepts covered

| Concept | Key idea |
|---|---|
| argon2id password hashing | Never store the password — store a PHC string: `$argon2id$v=19$m=19456,t=2,p=1$<salt>$<digest>`. Random salt every hash (same password, two hashes, never equal), a deliberately SLOW kdf (OWASP's floor — m=19MiB, t=2, p=1 — is exactly `Argon2::default()`), constant-time verify. Section 1. |
| JWT: three parts, signed NOT encrypted | `header.payload.signature`, base64url. Anyone can decode and READ the claims — no secret needed; the signature is an integrity proof, not a confidentiality one. jsonwebtoken 12: `encode(&Header, &claims, &EncodingKey)` / `decode::<T>(token, &DecodingKey, &Validation)`. Section 2. |
| exp + leeway | `Validation::default()` requires `exp` and ENFORCES it — with a 60s leeway for clock skew between servers, so "expired" means a full minute past. Wrong secret → `InvalidSignature`; past exp → `ExpiredSignature`. The verifier checks the clock, not just the signature. Section 2. |
| The token pair | access = stateless HS256 JWT, 15 minutes, verifiable with NO database call; refresh = 32 opaque random bytes, 7 days, a KEY IN REDIS (`jwt22:refresh:<jti>` → user_id, `EX` 7d) plus a session set (`jwt22:sessions:<uid>`, SADD). The stateless one can't be recalled, so its clock caps the blast radius; the durable one is revocable by deletion. Why BOTH exists: section 6. |
| Refresh rotation | Every refresh CONSUMES the old token — `GETDEL`, one atomic read-and-delete — and issues a fresh pair. A replayed (consumed) token gets 401. Rotation is also theft detection: a stolen token replayed after the real user spent it exposes BOTH parties (exercise 11 nukes the family). Section 6. |
| Logout = revoke | DEL the refresh key + SREM from the session set; idempotent — an unknown token gets the same 200, no existence oracle. And the honest caveat, demonstrated live: the access token the client ALREADY holds still verifies (stateless tokens can't be recalled). Exposure window ≤ ACCESS_TTL; the denylist (exercise 10) is the kill switch. Section 7. |
| Extractor + middleware pair | ONE `authenticate()` path, two faces: `CurrentUser` (`FromRequestParts` — 401 on every handler that needs a user) and `require_admin` middleware (401 unauthenticated vs 403 authenticated-but-wrong-role — the distinction clients need: retry credentials on the first, give up on the second). Per-route `.layer` wraps one route; Lesson 21's `route_layer` wrapped everything before it. Section 5. |
| No enumeration oracles | Every failure that could reveal "does this account exist?" answers identically: 401 body is the same for missing / garbage / expired / wrong-signature tokens; login 401 is the same for unknown email and wrong password; /forgot-password returns 200 with NO reset token for unknown emails. Sections 4–5, 8. |
| Forgot password | Reset token = 32 random bytes; the DB stores `sha256(token)`, never the token (a stolen DB leaks no usable links — sha256 suffices because the token is high-entropy, unlike a password); 15-min TTL; single-use (`used_at`); success revokes EVERY session — a password change is the panic button. DEMO ONLY: the token rides in the response because there is no mail server here. Section 8. |
| JWT ≠ database | /me fetches the email from Postgres, not from claims — a JWT is a proof of identity, a snapshot, not a data bus. The role lives inside the token (exercise 6: stale by design, window ≤ ACCESS_TTL). |
| Capstone self-test | Lesson 19's harness: oneshot against the REAL router, `TRUNCATE ... RESTART IDENTITY` + `FLUSHDB` reset, and the tour asserts its own story with real `assert_eq!` — every flip-probe in the exercises is a verified change of one of those assertions. Section 9. |

## Real-world notes

- **Why two tokens.** The access token is checked on EVERY request, so
  it must be cheap: a signature verification, no I/O. The refresh token
  is checked only when the access token dies (rare), so it can afford a
  Redis lookup — and that lookup is exactly what buys revocability.
  Pay the database on the rare path, not the frequent one.
- **Why the refresh token is opaque.** It's a random key, not a claim
  set: nothing to forge (no signature to break, no claims to tamper
  with), and revocation is a DEL. A "smart" refresh token (claims,
  expiry inside the token) would be stateless — and therefore
  unrevocable, which defeats its whole purpose.
- **The post-logout window is a product decision.** Most real systems
  accept it: 15 minutes of residual access after logout is tolerable
  for most threats, and the denylist tax (a Redis read per
  authenticated request) is real. If your threat model says no
  (banking, healthcare), pay the tax — exercise 10.
- **Roles in JWTs go stale.** Promote someone and their old token
  still says `role: user` until it expires or refreshes. The window is
  bounded by ACCESS_TTL; if you can't tolerate it, check the role
  against the DB in the middleware (paying a lookup per request) or
  shorten the TTL. Exercise 6 walks the experiment.
- **Reset tokens are stored hashed, and that's enough.** sha256 is
  normally the wrong tool for PASSWORDS (fast to brute-force — hence
  argon2id), but right for a high-entropy random token: there is no
  dictionary to attack, so the fast hash only protects the DB-at-rest
  case. Single-use + short TTL + revoke-all-sessions-on-success are
  the other three legs.
- **JWT_SECRET is the crown jewels.** Leak it and anyone can mint
  tokens for any user — rotation invalidates every access token at
  once (a feature: the kill switch for a leaked secret; clients fall
  back to refresh, and if refresh tokens are also suspect, revoke the
  session sets). 32+ random bytes, from the environment or a secrets
  manager, never a repo literal; the lesson refuses an EMPTY secret at
  startup (exercise 12).
- **argon2id parameters are a benchmark, not a config file.** Tune m/t/p
  so hashing costs ~50–100ms on your SLOWEST production machine — slow
  enough to hurt attackers, fast enough that login doesn't hurt users.
  The defaults here are OWASP's floor, which is where you should start.
- **401 vs 403 is a contract.** 401 = "show me credentials" (the
  client may be able to fix that); 403 = "I know exactly who you are
  and you may not" (retrying changes nothing). Collapsing them into
  one code forces clients to guess.

## Run it

First, the same containers as Lessons 19/21 (Docker):

```bash
docker run -d --name rustdemo-postgres \
    -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=rustdemo \
    -p 5433:5432 postgres:17-alpine
docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine
```

(5433/6399 on the host because 5432/6379 are taken on this machine —
point `DATABASE_URL` / `REDIS_URL` at whatever you choose.) Then, from
the repository root:

```bash
cargo run -p jwt_auth             # the guided tour
cargo run -p jwt_auth -- --serve  # the real API, on :3005
```

`JWT_SECRET` is optional (a dev default keeps the tour zero-setup; an
EMPTY value is refused outright — exercise 12 makes it mandatory).
Nothing listening → the lesson prints the setup commands and exits.
Serve mode seeds `admin@example.com` / `admin-password` (role admin,
idempotent) so the role gate has something to guard.

While `--serve` is up, walk the whole flow:

```bash
# register -> 201 {"id":...,"email":...,"role":"user"}  (409 on a duplicate, 400 on a short password)
curl.exe -s -X POST http://127.0.0.1:3005/register -H content-type:application/json -d '{\"email\":\"me@example.com\",\"password\":\"correct horse battery staple\"}'

# login -> {"access_token":"...","refresh_token":"...","token_type":"Bearer","expires_in":900}
curl.exe -s -X POST http://127.0.0.1:3005/login -H content-type:application/json -d '{\"email\":\"me@example.com\",\"password\":\"correct horse battery staple\"}'

# /me — paste the access_token; drop the header or garbage the token and watch 401
curl.exe -s http://127.0.0.1:3005/me -H 'authorization: Bearer <access_token>'

# refresh rotation — run TWICE with the same refresh_token: 200, then 401
curl.exe -s -X POST http://127.0.0.1:3005/refresh -H content-type:application/json -d '{\"refresh_token\":\"<refresh_token>\"}'

# the role gate — a user token gets 403; log in as the seeded admin and it's 200
curl.exe -s http://127.0.0.1:3005/admin/users -H 'authorization: Bearer <access_token>'
curl.exe -s -X POST http://127.0.0.1:3005/login -H content-type:application/json -d '{\"email\":\"admin@example.com\",\"password\":\"admin-password\"}'
```

## Exercises

1. **The key that isn't bytes.** In `jwts_up_close()`, uncomment the
   `EncodingKey::from_secret("a string, not bytes")` probe and build:
   ``error[E0308]: mismatched types ... expected `&[u8]`, found
   `&str` `` — signing keys are BYTES, and the compiler forces the
   `.as_bytes()` discipline before any key ever signs. Comment it back.
2. **The header you dropped.** Same section: uncomment
   `encode(&claims, &key)` and read TWO errors:
   ``error[E0061]: this function takes 3 arguments but 2 arguments were ``
   ``supplied `` — and an E0277 about `EncodingKey: Serialize` (the
   compiler trying every interpretation before giving up). The Header
   (which carries `alg`!) is part of what gets signed; dropping it
   changes the signature input. Comment it back.
3. **The wrong key, unwrapped.** Uncomment the `.expect("wrong key")`
   probe: ``panicked at ...: wrong key: Error(InvalidSignature) `` —
   the signature is over header+payload, so a different secret
   produces a different signature, mismatch, reject. Comment it back.
4. **The expired token, unwrapped.** Uncomment the `.expect("stale")`
   probe: ``panicked at ...: stale: Error(ExpiredSignature) ``. Recall
   the 60s leeway — the demo token is an HOUR past; one minute past
   would have PASSED validation. Comment it back.
5. **Flip the gate.** In `protecting_routes()`, change
   `assert_eq!(status, StatusCode::FORBIDDEN)` to `StatusCode::OK` and
   run: ``assertion `left == right` failed / left: 403 / right: 200``.
   Alice's token is valid and correctly SIGNED — the signature proves
   WHO, the role claim proves WHAT. Restore it.
6. **Stale roles.** Promote alice in Postgres
   (`UPDATE users SET role = 'admin' WHERE email = 'alice@example.com'`)
   and hit `/admin/users` with her OLD access token (issued before the
   promotion — in serve mode, log in as her, then promote, then reuse
   the token). Still 403: the middleware reads the role from the
   CLAIMS, not the DB. The token is a snapshot; the new role lands at
   her next refresh (≤ 15 min). Now weigh it: a stale role for 15
   minutes, or a DB lookup on every request? That's exercise 10's
   tradeoff in a different costume.
7. **Flip the replay guard.** In `refresh_rotation()`, change
   `assert_eq!(replay_status, StatusCode::UNAUTHORIZED)` to `OK`:
   ``left: 401 / right: 200`` — the consumed token is GONE (GETDEL),
   the replay is refused. Restore it.
8. **Flip the single-use guard.** In `forgot_password_flow()`, change
   `assert_eq!(reuse_status, StatusCode::BAD_REQUEST)` to `OK`:
   ``left: 400 / right: 200`` — `used_at` is set, the second use dies.
   Restore it.
9. **Everything in the claims.** Add `email` to `Claims`, sign it at
   login, and make `/me` serve the email from the token instead of
   Postgres. Then break it on purpose: change alice's email in the DB
   and watch /me lie with the stale one until her next refresh. What
   PII is now readable by anyone holding the token (base64 ≠
   encryption)? When is claims-as-cache the right call (stateless
   scale) and when is it a bug? Name three of each.
10. **The denylist.** Make logout (and password reset) actually kill
    access tokens: add a random `jti` to `Claims`, and on revoke
    `SETEX jwt22:denied:<jti> ACCESS_TTL 1`; in `authenticate()`,
    after signature+exp pass, check the denylist and 401 on a hit.
    The tour's "access token survives logout" assertion (and the
    matching smoke-test line) now flips to 401 — at the price of one
    Redis read per authenticated request. That's the statelessness
    tax; decide whether your threat model pays it.
11. **Revoke the family.** In `refresh_rotation()`, a replayed refresh
    token is theft-in-progress. On replay, revoke EVERY refresh token
    for that user (the session set is already there — SMEMBERS
    `jwt22:sessions:<uid>`, DEL each key, clear the set) so the thief
    AND the victim are forced to re-login; the victim's client hits
    401-on-refresh and re-authenticates. Log it loudly. This is what
    managed identity providers call token-family revocation.
12. **Secret hygiene.** The lesson ships a dev-default `JWT_SECRET` so
    the tour runs with zero setup. Make serve mode production-honest:
    refuse to start without `JWT_SECRET` (exit 1, with the generation
    command in the message — e.g.
    `openssl rand -base64 32`), and document rotation: changing the
    secret invalidates every access token at once — clients fall back
    to refresh, and a leaked secret is killed with one env change.
    Prove it: log in, change the secret, restart, watch /me 401.

## What's next

Identity is real now — registered, logged in, rotated, revoked,
recovered. But five APIs deep (Lessons 18–22), every one of them
shares the same weak spot: the contract lives in README tables and
curl snippets, and docs rot on contact with reality. Next comes
Lesson 23 — OpenAPI + Swagger: utoipa derives the spec from the very
types these handlers already use, Swagger UI serves it off the same
router, and the guided tour demands every status the spec promises.
Docs that can't drift from the code.

After that: where identity comes FROM. OAuth 2.0 and social login
("Sign in with Google/GitHub") — your server becomes an OAuth CLIENT:
the identity provider verifies the human, hands you a scoped token,
and you map that verified identity onto the `users` table built here
— same roles, same sessions, same gates, one less password to store.
The register/login/forgot flow of this lesson is the local half of
every real account system; federation is the half that wraps around
it. And Lesson 23's registry is exactly where that bearer scheme
gets documented — the lock icon and the Authorize button you'll see
in its explorer.
