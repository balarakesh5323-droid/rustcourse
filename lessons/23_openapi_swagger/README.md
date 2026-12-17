# Lesson 23 — OpenAPI + Swagger: API docs that can't drift from the code

Lessons 18–22 shipped five real APIs — routing, Postgres CRUD, S3
storage, rate limiting, JWT auth — and every one of them had the same
weak spot: the contract lived in README tables, curl snippets, and
head-math. This lesson makes the contract CODE. utoipa 6 derives the
OpenAPI 3.1 document from the types the handlers ALREADY use — doc
comments become descriptions, `$ref`s collect themselves, and
utoipa-swagger-ui serves the interactive explorer off the same router.
Two modes, like Lessons 19–22: the guided tour by default, or
`--serve` for the same API on `http://127.0.0.1:3006`. No containers —
the store is in-memory on purpose (docs are the subject, storage is
not), and the Swagger UI dist is VENDORED into the binary: fully
offline, no CDN, works on a plane.

## Concepts covered

| Concept | Key idea |
|---|---|
| utoipa 6: the types ARE the schemas | `#[derive(ToSchema)]` — the struct's doc comment becomes `description`, field comments become property descriptions, non-`Option` fields become `required`, Rust types map to OpenAPI types (`i64` → integer, `Vec<T>` → array). One type, two jobs: serde serializes it, ToSchema DESCRIBES it — the docs are a PROJECTION of the code, not a parallel artifact. Section 1. |
| `#[utoipa::path]`: operations where the behavior lives | The handler's doc comment becomes the operation's summary (first line) + description; `operationId` defaults to the function name; params, request body, and responses are declared in the attribute right next to the code. A doc typo is a COMPILE error, not a runtime surprise — exercises 1–4 prove it from four directions. Section 2. |
| The registry: `#[derive(OpenApi)]` | `paths(...)` collects the annotated handlers; `info.title`/`version` come from Cargo.toml at macro-expansion time (zero duplication, can't drift); `tags(...)` group the UI; `servers(...)` say where the API lives. Output: OpenAPI **3.1.0** — the JSON-Schema-native revision. Section 3. |
| The two ways generated docs still rot | DRIFT: a handler stays on the router but drops out of `paths(...)` — routes and docs are TWO macros and nothing couples them; the `ROUTES` constant + drift check are the bridge. DANGLING: a `$ref` points at a schema that isn't in components — the spec compiles, serves, and renders broken pages. Both checks run on EVERY tour run; exercises 5–6 break them on purpose, because a check nobody has seen fail is a check nobody believes. Section 4. |
| Swagger UI, vendored | `SwaggerUi::new("/swagger-ui").url(...)` converts into a Router and merges into the API's OWN router: one port, one process, one deploy unit. The `vendored` feature embeds the UI dist in the binary — no CDN fetch, no outbound call at runtime. `/api-docs/openapi.json` serves the spec the UI consumes. Section 5. |
| One error shape | Every 4xx answers with the same documented `Error` schema (`{"error": "..."}`), `$ref`'d from every failure response — clients learn one body, and the spec says so. Sections 1, 6. |
| The contract loop closes | Section 6 demands every status the spec documents — 200/201/204/400/404, the Error bodies, the `Location` header, the `?tag=` filter — through the same oneshot harness as Lessons 19–22. The tour asserts its own story: docs that DESCRIBE the API vs docs that ARE the API's description. |

## Real-world notes

- **Why generate the docs at all.** A hand-written spec rots on
  contact with reality: the code ships, the spec lags, and everyone
  stops trusting it. Generated docs are a projection of the code —
  change a type and the spec changes with it. The rot that REMAINS
  (drift, dangling refs) is exactly what section 4 checks for, and
  what every real docs pipeline — CI spec checks, contract tests — is
  actually about.
- **Code-first vs spec-first.** This lesson is code-first: utoipa
  derives the spec from the handlers. The other school writes the
  OpenAPI document first and CODEGENS the handlers from it
  (openapi-generator and friends). Both work; what kills you is
  halfway — a spec nobody generates from and handlers nobody check
  against. Pick a side and make the other side derive.
- **OpenAPI 3.1 is the default here** (utoipa 6): JSON-Schema-native
  (`type: ["string", "null"]` where 3.0 said `nullable: true`, `$ref`
  siblings allowed). Most tooling reads 3.1 fine now, but know which
  revision you emit — clients on old generators will ask.
- **Vendored Swagger UI trades size for sovereignty.** The UI ships
  inside the binary: no CDN script tag to hijack, no outbound call to
  fail, works air-gapped. The cost is ~1MB of embedded assets and
  updates-by-crate-bump. For a public API you might serve the UI from
  a CDN instead — for an internal one, vendored is the honest default.
- **Routes and docs are two macros.** Nothing in the type system
  couples `.route("/articles", ...)` with `paths(list_articles)`.
  Section 4's `ROUTES` constant + drift check is the minimal bridge;
  a real team runs the same check in CI, or goes further and fails
  the build on any undocumented route (the fallback is every
  framework's favorite place to hide an endpoint).
- **Coherence is a runtime property.** A `$ref` that resolves is a
  fact about the DOCUMENT, not the code — a refactor, a modifier, or
  a hand-edited component can leave it dangling, and the spec still
  compiles and serves. Walk every `$ref` (section 4) and assert it
  exists in components. Swagger UI rendering a broken page is not a
  test plan.
- **The Error schema is a contract too.** One documented failure body
  `$ref`'d from every 4xx beats five ad-hoc strings: clients write one
  error handler, and the spec's error surface is exactly one schema.
- **What this lesson skips on purpose:** security schemes
  (`#[openapi(security = ...)]` + the bearer/JWT scheme declarations
  Lesson 22's API would document), webhooks, and multi-version specs.
  utoipa supports all three — the registry attribute grows without
  changing the model. Exercise 9 walks the first one.

## Run it

No containers, nothing to set up — from the repository root:

```bash
cargo run -p openapi_swagger             # the guided tour
cargo run -p openapi_swagger -- --serve  # the real API, on :3006
```

With `--serve` up, open the explorer:
`http://127.0.0.1:3006/swagger-ui` — every endpoint, every documented
status, "Try it" buttons, and the raw spec at
`http://127.0.0.1:3006/api-docs/openapi.json`. Or walk it with curl:

```bash
# list -> 200 with the two seeded articles; ?tag=rust narrows to one
curl.exe -s http://127.0.0.1:3006/articles
curl.exe -s "http://127.0.0.1:3006/articles?tag=rust"

# create -> 201 + Location header (an empty title gets the documented 400)
curl.exe -s -i -X POST http://127.0.0.1:3006/articles -H content-type:application/json -d '{\"title\":\"Third wheel\",\"body\":\"the new kid on the block\",\"tags\":[\"smoke\"]}'
curl.exe -s -i -X POST http://127.0.0.1:3006/articles -H content-type:application/json -d '{\"title\":\"\",\"body\":\"x\",\"tags\":[]}'

# fetch / delete -> 200 / 204; unknown id -> 404 {"error":"article not found"}
curl.exe -s http://127.0.0.1:3006/articles/3
curl.exe -s -i -X DELETE http://127.0.0.1:3006/articles/3
```

(The tour and serve mode share ONE router — `build_app` is the single
place routes AND the Swagger UI merge are registered, so the docs you
explore are the API you run.)

## Exercises

1. **The type that isn't a schema.** In `create_article`'s
   `#[utoipa::path]`, swap the 400 line's body for `body = Untyped`
   and build: ``error[E0277]: the trait bound `Untyped: ToSchema` is
   not satisfied `` — utoipa can only describe types that ARE schemas
   (`Untyped` lives at the bottom of the file: it serializes fine,
   but it isn't a schema). Comment it back.
2. **The type that doesn't exist.** Same spot, `body = Ghost`:
   ``error[E0425]: cannot find type `Ghost` in this scope `` — a doc
   typo is a COMPILE error, not a runtime surprise: the macro sees the
   attribute before anything runs. Comment it back.
3. **The handler that forgot.** Add `undocumented` (bottom of file —
   it has NO `#[utoipa::path]` attribute) to `ApiDoc`'s `paths(...)`
   and build: ``error[E0425]: cannot find type `__path_undocumented`
   in this scope``, then ``error[E0433]: cannot find module or crate
   `__path_undocumented` in this scope `` — the derive references a
   hidden module generated per ANNOTATED handler; an unannotated one
   leaves nothing to point at. The fix is on the function: annotate
   it. Comment it back.
4. **The typo'd registry.** On `ApiDoc`'s `#[openapi(...)]`, write
   `pathz(...)` instead of `paths(...)` and build: ``error:
   unexpected attribute, expected any of: handlers, components,
   modifiers, security, tags, external_docs, servers, nest, version``
   — the parser enumerates what it knows (and the list is slightly
   stale: `paths`/`info` are accepted but not listed). Comment it
   back.
5. **Spec↔router drift.** Comment out `list_articles,` in `ApiDoc`'s
   `paths(...)` — the handler stays registered on the router, but the
   spec loses GET /articles — and run: ``panicked at ...: SPEC DRIFT:
   GET /articles is registered on the router but missing from the
   spec ``. Routes and docs are TWO macros and nothing couples them;
   the drift check is the bridge. Restore it.
6. **The dangling $ref.** Uncomment `modifiers(&GhostRef),` in
   `ApiDoc`'s `#[openapi(...)]` (the `Modify` impl lives at the
   bottom) and run: ``panicked at ...: DANGLING $ref:
   #/components/schemas/Ghost — components.schemas has no such
   schema ``. The spec COMPILES and the server serves it — Swagger UI
   would render broken pages. Coherence is a runtime property: check
   it. Comment it back.
7. **The undocumented lie.** In `create_article`, comment out the
   `if body.title.trim().is_empty()` block and run — the tour's
   empty-title POST gets 201 instead of the documented 400:
   ``assertion `left == right` failed / left: 201 / right: 400``
   (`StatusCode`'s Debug is the bare code). The tour demands every
   status the spec promises. Restore it.
8. **The filter that leaks.** In `list_articles`, replace the filter
   closure with `.filter(|_| true)` (match everything) and run — the
   `?tag=ghost` probe gets 2 articles: ``assertion `left == right`
   failed: TAG FILTER LEAKED: expected 0 articles for tag=ghost, got
   2 ``. The spec documents `?tag=...`; the tour proves it filters.
   Restore it.
9. **Document the bearer.** Lesson 22's API required an
   `Authorization: Bearer` header — and this lesson's spec documents
   no security at all. Two verified pieces close that gap. First the
   scheme: utoipa 6 declares it at RUNTIME through the same `Modify`
   machinery exercise 6 uses (there is NO `security_scheme` attribute
   on `#[openapi]` — the parser rejects it). Write a modifier that
   keeps the collected schemas and inserts the scheme:
   `openapi.components.get_or_insert_with(Default::default)`, then
   `.security_schemes.insert("bearer_auth".to_string(),
   SecurityScheme::Http(HttpBuilder::new()
   .scheme(HttpAuthScheme::Bearer).bearer_format("JWT").build()))` —
   imports: `utoipa::openapi::security::{SecurityScheme, HttpBuilder,
   HttpAuthScheme}`; register it with `modifiers(&YourModifier)`.
   Second the requirement, on a path attribute:
   `security(("bearer_auth" = []))` (name + bracketed scopes; empty =
   no scopes). The explorer then grows a lock icon and an Authorize
   button, and `components.securitySchemes` in the spec says
   bearer+JWT. Prove the doc is honest: add a protected probe route
   that 401s without a token, demand the 401 in the tour, and declare
   the scheme on it.

## What's next

The contract is code now — change a type and the spec changes with
it. What this API still lacks is a DOOR: every route is public, and
the honest comment Lesson 18 carried ("a REAL system verifies a
signature here") has no counterpart yet. Lesson 24 builds it —
AUTHORIZATION: permissions as data (`article:read`), roles you
reshape at runtime through an API, wildcards with pinned semantics,
and the 401-vs-403 distinction. Lesson 23's articles API finally
gets its lock.

The horizon after that is where identity comes FROM: OAuth 2.0 and
social login ("Sign in with Google/GitHub"), the thing Lesson 22's
README pointed at. Your server becomes an OAuth CLIENT: the identity
provider verifies the human, hands you a scoped token, and you map
that verified identity onto the users and roles Lesson 24 made
dynamic. With this lesson's discipline, the new flows land documented
the moment they land: a security scheme in the registry, a lock icon
in the explorer, and a tour that demands every status.