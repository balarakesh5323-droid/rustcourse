# Lesson 25 — Multi-tenancy: one binary, many worlds, every query scoped

Lessons 22–24 shipped ONE world: login, articles, roles as data, all
inside a single tenant. This lesson adds the dimension every SaaS
eventually needs — the tenant column. One binary serves acme and
globex at the same time, and the fence between them is made of
fail-closed checks: identity is `(tenant, username)`, not username —
alice is admin in acme and a viewer in globex, two different humans
who happen to share a name. The tenant rides in `X-Tenant-ID` on
every request; sessions are tenant-bound at issue; users, roles,
articles, and id sequences are per-tenant; and `/platform/*` runs a
second door — the control plane — keyed by its own credential. Two
modes, like Lessons 19–24: the guided tour by default, or `--serve`
for the same API on `http://127.0.0.1:3008`. No containers — the store
is in-memory on purpose (the TENANCY MODEL is the subject, storage is
not), the same call Lessons 23/24 made.

## Concepts covered

| Concept | Key idea |
|---|---|
| Identity is (tenant, username) | The store's user key is a TUPLE: `("acme", "alice")` and `("globex", "alice")` are two users, two roles, two powers — same name, two principals. The anti-pattern is shipped as code at the bottom: a map keyed by username alone collapses the two alices into one entry, and which alice it finds is the map's ordering, not the request. Sections 1, 3. |
| The tenant rides on every request | `X-Tenant-ID` is resolved first, before authentication: missing → 400 ("X-Tenant-ID header required"), unknown → 404 ("unknown tenant"). Everything downstream is scoped by the answer. Production usually takes the tenant from the SUBDOMAIN instead (exercise 6). Sections 2, 7. |
| Sessions are tenant-bound at issue | Login stores `token → (tenant, username)`; every protected request checks the token's tenant EQUALS the header's. Cross it and the request dies 401 ("token not valid for tenant globex") — the fence cuts both ways. Identity does not travel between worlds. Sections 2, 4. |
| Per-tenant everything | Users, roles (globex has NO admin — the gap is real), articles, and id sequences are each tenant's own: `("acme", 1)` and `("globex", 1)` are DIFFERENT articles, both can exist, and globex's world simply ends where its data does. Section 3. |
| Pooled isolation, one forgotten filter from disaster | One store, every query scoped: `list_articles`/`get_article` carry `tenant_id == tenant` — the in-memory `WHERE tenant_id = ?`. Exercise 1 deletes ONE filter and every tenant sees every world; exercise 7 is the structural answer (RLS, schema-per-tenant). Sections 1, 3, 7. |
| Suspension is a kill switch | Ops suspends a tenant and EVERY tenant-plane request from it fails closed 403 ("tenant suspended") — including login. Sessions survive suspension; access does not. Activate reverses it without re-issuing credentials. Section 4. |
| Control plane vs data plane | `/platform/*` is keyed by a DIFFERENT credential (`X-Platform-Key`), never by a tenant token: credentials do not cross planes. Its 404 says "tenant not found" — the platform plane's own vocabulary, distinct from the tenant plane's "unknown tenant". Section 5. |
| The contract loop closes | Section 6 demands every route and every status the API can return — 200, 201, 204, 400, 401 (×6 kinds), 403 (×2 kinds), 404 (×3 kinds), 409 — through the same oneshot harness as Lessons 19–24, each with its exact documented Error body. |

## Real-world notes

- **Pooled, siloed, or bridged — pick your fence.** This lesson is
  POOLED: one store, one schema, a `tenant_id` on everything, and the
  isolation lives in the application's query filters. It's the cheapest
  model and the most fragile — exercise 1 is one forgotten filter from
  a cross-tenant leak. SILO (database-per-tenant) and schema-per-tenant
  are the structural answers (exercise 7): the fence moves into the
  DATABASE, where a forgotten WHERE cannot cross it.
- **Two alices are normal.** Globally unique usernames are a luxury
  the early web could afford; tenant-scoped names (or emails plus
  per-tenant membership rows) are the SaaS reality. The moment you
  scope names, every lookup, session, and permission check must carry
  the tenant — or your "alice" resolves to whoever the map's ordering
  finds first (the shipped anti-pattern, at the bottom of main.rs).
- **Tenant-bound tokens are the fence JWTs get wrong.** A session
  token (or a JWT — claim `tenant_id`, verify it equals the request's
  tenant) is meaningless without the tenant it was issued FOR. This
  lesson's check is three lines and fails closed; the real-world bug
  it prevents is "valid token, wrong world", which reads as a success
  to every layer that isn't checking.
- **The control plane gets its own credential, never a tenant's.**
  Ops endpoints (create/suspend/activate tenants) are authenticated by
  platform key — in production, mTLS or short-lived service tokens,
  rotated. Section 5 proves the fence: a TENANT token on `/platform/*`
  is a 401 like any other. Suspend is the kill switch you reach for
  on abuse reports and non-payment: sessions survive (a paid-up
  tenant shouldn't re-log-in), access does not.
- **"Unknown tenant" vs "invalid credentials" — two different leaks.**
  Within a tenant, wrong password and unknown user share ONE 401 body
  (no enumeration — Lesson 24, kept). ACROSS tenants, an invented id
  gets a 404: whether a tenant exists is a product question (Salesforce
  lets you probe account names; a privacy product might not). Decide
  your vocabulary deliberately; exercise 5 lets every invented tenant
  through and the result is an EMPTY WORLD that looks real.
- **Per-tenant ids mean bare ids are meaningless.** Both tenants hold
  an "article 1"; the identity is `("acme", 1)`. Every route, cache
  key, log line, and URL you design for a pooled system should make
  the tenant half of the identity visible — `DELETE /articles/1` is a
  coin flip without the tenant header behind it.
- **What this lesson skips on purpose:** subdomain-based tenant
  resolution (exercise 6), row-level security / schema-per-tenant
  (exercise 7), per-tenant rate limits and quotas, audit logs for
  platform actions, and tenant onboarding — the capstone ideas.

## Run it

No containers, nothing to set up — from the repository root:

```bash
cargo run -p multi_tenancy             # the guided tour
cargo run -p multi_tenancy -- --serve  # the real API, on :3008
```

Seeded logins (dev seeds — the tour and the server both print them).
Note the two alices: same password, DIFFERENT principals.

| Tenant | User | Password | Role | Effective permissions |
|---|---|---|---|---|
| acme | alice | alice-password | admin | `*` |
| acme | bob | bob-password | editor | `article:read`, `article:write` |
| acme | carol | carol-password | viewer | `article:read` |
| globex | alice | alice-password | viewer | `article:read` |
| globex | dave | dave-password | editor | `article:read`, `article:write` |

The platform key is `ops-key` (sent as `X-Platform-Key` — serve mode
prints it too). Walk the fences with curl (paste tokens where
`<...>` appears):

```bash
# login is tenant-scoped: no X-Tenant-ID -> 400; X-Tenant-ID: nowhere -> 404 unknown tenant
curl.exe -s -X POST http://127.0.0.1:3008/login -H content-type:application/json -d '{\"username\":\"alice\",\"password\":\"alice-password\"}'
curl.exe -s -X POST http://127.0.0.1:3008/login -H x-tenant-id:acme -H content-type:application/json -d '{\"username\":\"alice\",\"password\":\"alice-password\"}'

# the two alices: same name, two worlds — acme's alice gets ["*"], globex's gets ["article:read"]
curl.exe -s -X POST http://127.0.0.1:3008/login -H x-tenant-id:globex -H content-type:application/json -d '{\"username\":\"alice\",\"password\":\"alice-password\"}'

# every tenant-plane request carries BOTH the token AND its tenant:
curl.exe -s http://127.0.0.1:3008/me -H 'authorization: Bearer <acme-token>' -H x-tenant-id:acme
curl.exe -s http://127.0.0.1:3008/me -H 'authorization: Bearer <globex-token>' -H x-tenant-id:globex

# THE FENCE — acme's alice token against globex's header -> 401 token not valid for tenant globex
curl.exe -s http://127.0.0.1:3008/articles -H 'authorization: Bearer <acme-token>' -H x-tenant-id:globex

# same id, different worlds: article 1 is the roadmap in acme and the security policy in globex
curl.exe -s http://127.0.0.1:3008/articles/1 -H 'authorization: Bearer <acme-token>' -H x-tenant-id:acme
curl.exe -s http://127.0.0.1:3008/articles/1 -H 'authorization: Bearer <globex-token>' -H x-tenant-id:globex

# control plane: a DIFFERENT credential — a tenant token here is a 401 like any other
curl.exe -s http://127.0.0.1:3008/platform/tenants -H 'x-platform-key: ops-key'
curl.exe -s http://127.0.0.1:3008/platform/tenants -H 'authorization: Bearer <acme-token>'

# the kill switch: suspend globex — every globex request (even login) now 403 tenant suspended
curl.exe -s -i -X POST http://127.0.0.1:3008/platform/tenants/globex/suspend -H 'x-platform-key: ops-key'
curl.exe -s http://127.0.0.1:3008/articles -H 'authorization: Bearer <globex-token>' -H x-tenant-id:globex

# ...and activate reverses it: sessions survived; ACCESS resumes
curl.exe -s -i -X POST http://127.0.0.1:3008/platform/tenants/globex/activate -H 'x-platform-key: ops-key'
```

(The tour and serve mode share ONE router — `build_app` is the single
place routes are registered, so what you curl is what the tour
demands.)

## Exercises

1. **The filter nobody exercises.** In `Store::list_articles`, delete
   the `.filter(|article| article.tenant_id == tenant)` line and run —
   the tour's first list probe (section 3) sees EVERY world's articles
   and halts: ``assertion `left == right` failed / left: 3 / right:
   2`` — acme's list grew to three because globex's article bled in.
   One forgotten filter, and every tenant sees every world. Restore
   it.
2. **The fence that lets identity travel.** In `authenticate`,
   comment out the three-line check that the token's tenant must EQUAL
   the request's tenant (the comment shows the lines) and run — the
   cross-tenant probe in section 4 gets 200 instead of 401:
   ``assertion `left == right` failed / left: 200 / right: 401``.
   Without the check, acme's alice token opens globex's world: the
   handler scopes by the HEADER's tenant, so the request silently
   becomes "alice in globex". Restore it.
3. **The get-by-id that forgot WHERE.** In `Store::get_article`,
   delete the `article.tenant_id == tenant` part of the find closure
   and run — the tour halts EARLY, in section 1, before any HTTP:
   ``panicked at ...: the same id names different articles in
   different worlds``. Skip that assertion and section 3's globex
   `GET /articles/1` probe is handed ACME's article 1: ``left:
   String("Acme Q3 Roadmap") / right: String("Globex Security
   Policy")``. `(tenant, id)` is the identity — never id alone.
   Restore it.
4. **The kill switch that doesn't kill.** In `ensure_active`, comment
   out the match arm's body (make the whole match `=> Ok(())`, as the
   comment shows) and run — the suspension probe in section 4 gets 200
   instead of 403: ``assertion `left == right` failed / left: 200 /
   right: 403``. A suspended tenant that keeps serving is not
   suspended. Restore it.
5. **The guard that admits everyone.** In `resolve_tenant`, comment
   out the three-line unknown-tenant guard and run — the
   unknown-tenant probe in section 2 gets 401 instead of 404:
   ``assertion `left == right` failed / left: 401 / right: 404``. An
   accepted unknown tenant is an EMPTY WORLD that looks real: every
   scoped query returns nothing, and nothing looks like success.
   Restore it.
6. **Build: subdomain resolution.** Headers are a teaching device;
   production SaaS takes the tenant from the hostname —
   `acme.app.com` and `globex.app.com` ARE the tenancy. Move it: parse
   the `Host` header (strip the port, take the first label —
   `globex.localhost:3008` → `globex`), and have `resolve_tenant`
   prefer it over `X-Tenant-ID`, falling back to the header when the
   host is bare (`127.0.0.1`) so the tour keeps passing. Unknown
   subdomain → the same 404 "unknown tenant". Prove it without DNS:
   `curl.exe -s http://127.0.0.1:3008/articles -H 'Host: globex.localhost:3008' -H 'authorization: Bearer <globex-token>'`
   — and then try `Host: nowhere.localhost:3008` (404) and a token
   from the wrong subdomain (the fence still holds). Notice what this
   buys: the tenant is now part of the URL, so no caller can forget
   the header — and the browser enforces same-origin isolation per
   tenant for free.
7. **Build: structural isolation.** Every fence in this lesson is
   APPLICATION code — exercises 1–5 are five ways one careless edit
   breaks it. Make the database enforce what the app promises. With
   Lesson 19's Postgres: a `tenant_id` column (in every composite
   index), `ENABLE ROW LEVEL SECURITY` plus a policy
   `USING (tenant_id = current_setting('app.tenant')::text)`, and one
   `SET LOCAL app.tenant = '<id>'` per request/connection. The proof
   that matters: delete an app-level filter (exercise 1's edit) and
   show the query STILL cannot cross tenants — the fence outlived the
   code that forgot it. Sketch the schema-per-tenant and
   database-per-tenant variants too (siloing): same policy question,
   different blast radius.

## What's next

One binary, many worlds — but WHO the humans are is still a password
this lesson stores itself. The horizon Lesson 22's README pointed at
(and Lesson 24's) is where identity comes FROM: OAuth 2.0 and social
login ("Sign in with Google/GitHub"). Your server becomes an OAuth
CLIENT: the identity provider verifies the human, hands you a scoped
token, and you map that verified identity onto the `(tenant,
username)` principals this lesson made — the tenant is just another
claim to check when the session is issued. With Lesson 23's
discipline and this lesson's fences, the new flows land tenant-bound
the moment they land.