# Lesson 24 — RBAC: roles as data, permissions checked per request

Lessons 18–23 shipped six real APIs — routing, Postgres CRUD, S3
storage, rate limiting, JWT auth, OpenAPI docs — and every gate in
them was the same shape: a hardcoded check. Lesson 22's
`require_admin` compared a role COLUMN (`CHECK IN ('user','admin')`)
against a string; a new role meant a migration. This lesson flips it:
permissions (`article:read`), roles (named bundles), and assignments
(user → role) are DATA in the store — created, reshaped, and deleted
through an API, in effect on the next request, no redeploy. Login is
Lesson 22's kdf (argon2id) feeding opaque session tokens; every
protected route demands a permission and answers 401 ("who are you?")
or 403 ("may you do this?") — never both for the same failure. Two
modes, like Lessons 19–23: the guided tour by default, or `--serve`
for the same API on `http://127.0.0.1:3007`. No containers — the store
is in-memory on purpose (the AUTHORIZATION MODEL is the subject,
storage is not), the same call Lesson 23 made.

## Concepts covered

| Concept | Key idea |
|---|---|
| Authorization is DATA | No `enum Role`, no `match user.role` — permissions, roles, and assignments are rows in the store, managed through `/roles` and `/users/{name}/roles`. A policy change is an API call, not a code change: section 4's money shot — carol's DELETE flips 403 → 204 after an admin creates and assigns a role, and back to 403 after the role is deleted. Sections 1, 4. |
| Login: argon2id in, opaque token out | Lesson 22's kdf verifies the password; the server hands out 32 bytes from the OS CSPRNG and maps token → username. One error body for wrong password AND unknown user — no account enumeration. Section 2. |
| 401 vs 403: two questions, two codes | Every protected handler is `require_permission` then the work: no/unknown credentials → 401 ("authentication required" / "invalid or expired token"); known credentials, missing permission → 403 naming it ("missing permission: article:write"). Clients branch on the difference: 401 → retry login, 403 → stop. Sections 2, 3. |
| Wildcard permissions, pinned | `grants(granted, required)` is the entire policy engine: exact match, `*` = `*:*` spelled short, `article:*`, `*:read` — resources must match (or one is `*`) AND actions must match (or one is `*`). Eight rows asserted one by one; exercise 5 breaks the arms and the tour halts in section 1. Sections 3, 5. |
| Effective permissions = the union | A user may hold several roles; `GET /me/permissions` shows the raw union their roles grant, wildcards verbatim, sorted. Dangling role names (deleted out from under an assignment) contribute nothing — revocation propagates by construction. Sections 1, 4. |
| Dynamic means dangerous | The role-management endpoints ARE the most privileged in the API: whoever calls them can grant themselves anything (exercise 6 downgrades that gate in one edit and carol escalates). Permission strings are data the compiler cannot check (exercise 4: `article:wite`). Wildcards concentrate power (section 5). |
| The contract loop closes | Section 6 demands every route and every status the API can return — 200, 201, 204, 401 (×2 kinds), 403, 404, 409 — through the same oneshot harness as Lessons 19–23, each with its exact documented Error body. |

## Real-world notes

- **Why roles-as-data beats a role column.** Lesson 22's
  `CHECK (role IN ('user','admin'))` kept its roles honest — and every
  new role was a migration, every "bob may delete THIS ONE THING" a
  code change plus a redeploy. Data flips both: create a role, assign
  it, done (section 4). Real systems put these four maps in Postgres
  (Lesson 19's stack) and cache lookups; the model below is identical
  either way.
- **Opaque session tokens vs JWTs — the other valid school.** Lesson
  22 built stateless JWTs (no lookup, hard revocation); this lesson
  hands out opaque tokens (one map lookup, revocation = delete a row).
  Both are "something the server trusts after the login check" — the
  authorization subject starts AFTER that choice, which is why this
  lesson can use either.
- **401 vs 403 is a contract, not a style.** Clients branch on it:
  401 → refresh or re-login; 403 → stop and tell the human. Exercise 3
  collapses them in one edit and the tour's no-token probe panics —
  the same bug that makes clients hammer login endpoints with 403s.
- **Permission strings are data.** The compiler cannot catch
  `article:wite` (exercise 4) — the typo ships, and the 403 body names
  it. Real teams add constants or enums at the boundary plus a test
  per (route, permission) pair; this tour IS that test — it demands
  every grant in the seeded matrix, including the negatives.
- **Wildcards are a footgun.** `article:*` is a superuser for
  articles; `*` is one for everything — and exercise 5 proves the
  seeded world depends on them. Grant the narrowest string that works,
  audit the rest, and pin the matcher's semantics (section 5) so a
  refactor can't quietly change what "granted" means.
- **Dynamic policy demands audit logs.** Every write to `/roles`,
  `/roles/{name}/permissions`, `/users/{name}/roles` mutates WHO CAN
  DO WHAT — real systems log actor, target, and before/after on each
  one, because "who gave carol delete, and when?" is the first
  question after any incident. (Capstone ideas below.)
- **What this lesson skips on purpose:** session expiry + refresh
  rotation (Lesson 22 has it), permission caching at scale, ABAC
  (attribute-based) rules, multi-tenancy, and OpenAPI docs — exercise
  8 is the capstone that puts Lesson 23's machinery on this door.

## Run it

No containers, nothing to set up — from the repository root:

```bash
cargo run -p rbac             # the guided tour
cargo run -p rbac -- --serve  # the real API, on :3007
```

Seeded logins (dev seeds — the tour and the server both print them):

| User | Password | Role | Effective permissions |
|---|---|---|---|
| alice | alice-password | admin | `*` |
| bob | bob-password | editor | `article:read`, `article:write` |
| carol | carol-password | viewer | `article:read` |

Walk the door with curl (paste tokens where `<...>` appears):

```bash
# login -> 200 {"token":"...","username":"alice"}; wrong password -> 401 (same body as unknown user)
curl.exe -s -X POST http://127.0.0.1:3007/login -H content-type:application/json -d '{\"username\":\"alice\",\"password\":\"alice-password\"}'

# no token -> 401 {"error":"authentication required"}; carol's token on a write route -> 403 naming the permission
curl.exe -s http://127.0.0.1:3007/articles
curl.exe -s http://127.0.0.1:3007/articles -H 'authorization: Bearer <carol-token>'
curl.exe -s -X POST http://127.0.0.1:3007/articles -H 'authorization: Bearer <carol-token>' -H content-type:application/json -d '{\"title\":\"overreach\",\"body\":\"x\",\"tags\":[]}'

# self-service: what does MY token grant, exactly?
curl.exe -s http://127.0.0.1:3007/me/permissions -H 'authorization: Bearer <carol-token>'

# THE FLIP — as alice: create a role, assign it to carol, and carol's 403 becomes 204
curl.exe -s -X POST http://127.0.0.1:3007/roles -H 'authorization: Bearer <alice-token>' -H content-type:application/json -d '{\"name\":\"moderator\",\"permissions\":[\"article:*\"]}'
curl.exe -s -X POST http://127.0.0.1:3007/users/carol/roles -H 'authorization: Bearer <alice-token>' -H content-type:application/json -d '{\"role\":\"moderator\"}'
curl.exe -s -i -X DELETE http://127.0.0.1:3007/articles/1 -H 'authorization: Bearer <carol-token>'
```

(The tour and serve mode share ONE router — `build_app` is the single
place routes are registered, so what you curl is what the tour
demands.)

## Exercises

1. **The auth check nobody exercises.** In `login`, replace
   `verify_password(&body.password, &user.password_hash)` with `true`
   and run — the wrong-password probe gets 200 instead of 401:
   ``assertion `left == right` failed / left: 200 / right: 401``. An
   auth check nobody exercises is an auth check nobody has. Restore
   it.
2. **The token that isn't a credential.** In `login`, replace
   `random_hex(32)` with `body.username.clone()` and run — the entropy
   assertion panics: ``panicked at ...: a session token must carry real
   entropy (32 bytes from OsRng) — never derived from the username``.
   Verified further: drop that check too and section 6's ghost-token
   probe gets 200 — after alice logs in, her name IS her session.
   Tokens carry ENTROPY, not identity. Restore it.
3. **The 401 you can't retry.** In `authenticate`, swap the
   no-header path's `UNAUTHORIZED` for `FORBIDDEN` and run — the
   tour's no-token probe gets 403: ``assertion `left == right` failed /
   left: 403 / right: 401``. 401 means "who are you?" (clients retry
   logins on 401); 403 means "I know who you are, and no". Restoring
   one into the other is a real-world bug. Restore it.
4. **The permission the compiler can't check.** In `create_article`,
   change `"article:write"` to `"article:wite"` and run — the 403 body
   NAMES the typo, so carol's body assertion in section 3 panics
   first: ``left: Object {"error": String("missing permission:
   article:wite")} / right: Object {"error": String("missing
   permission: article:write")}``. Skip that one and bob's create 403s
   instead of 201. Permission strings are DATA — real teams add
   constants plus a test per pair. Restore it.
5. **The wildcard that carries everything.** In `grants()`, replace
   both wildcard arms with `false` (the comment shows the two lines)
   and run — the tour halts in section 1, before any HTTP: ``panicked
   at ...: admin's * must grant everything``. Alice's `"*"` is the only
   seeded grant that isn't an exact match; skip that assertion and
   section 3's admin DELETE probe gets 403 instead of 204. Restore
   it.
6. **The gate that matters most.** In `create_role`, change
   `"role:manage"` to `"article:read"` and run — carol's escalation
   attempt in section 4 SUCCEEDS: ``assertion `left == right` failed /
   left: 201 / right: 403``. Privilege escalation in one edit: whoever
   can call the role-management endpoints can grant themselves
   anything. Gate them hardest and audit them. Restore it.
7. **The grant that never landed.** In `update_role_permissions`,
   comment out the `for permission in &body.add` loop and run — the
   PUT answers 200 but the permissions are unchanged: ``assertion
   `left == right` failed: the grant must land in the role's permission
   set / left: Array [String("article:read"), String("article:write")]
   / right: Array [String("article:delete"), String("article:read"),
   String("article:write")]``. Dynamic policy means the API MUTATES
   authorization — every write here deserves an audit log. Restore
   it.
8. **The capstone: document this door.** This API has eleven routes
   and seven distinct statuses (200/201/204/401/403/404/409) — and no
   docs at all. Lesson 23's machinery applies unchanged: `ToSchema` on
   the domain types, `#[utoipa::path]` per handler (every handler
   already documents the permission it demands), a registry with the
   bearer scheme from Lesson 23's exercise 9, and the drift +
   dangling-`$ref` checks. Two lessons, one door: a spec that can't
   drift, on an authorization model that reshapes at runtime. Start
   from `build_app` — the routes are all there.

## What's next

Authorization is data now — reshape it at runtime and the next
request obeys. One dimension is still missing, though: there is only
ONE world. Lesson 25 adds the tenant column every SaaS eventually
needs — identity becomes `(tenant, username)`, sessions bind to a
tenant at issue, and `/platform/*` runs a control plane beside the
data plane. The authorization subject this lesson made dynamic is
exactly what Lesson 25 scopes per tenant. Beyond that waits the
horizon Lesson 22's README pointed at: OAuth 2.0 and social login —
where the verified identity comes FROM, ready to map onto whatever
world it belongs to.