---
id: multi-tenancy-architecture
title: Multi-Tenancy Architecture & Fail-Closed Isolation
shortDescription: Pooled multi-tenancy, composite `(tenant, user)` scopes, tenant-bound tokens, dual-plane separation (`X-Tenant-ID` vs `X-Platform-Key`), and suspension kill switches.
category: rust-backend-development
difficulty: advanced
tags:
  - multi-tenancy
  - isolation
  - security
  - rbac
  - control-plane
aliases:
  - tenant isolation
  - pooled tenancy
  - control plane vs data plane
prerequisites:
  - rbac-authorization
  - jwt-authentication-and-argon2
related:
  - postgresql-and-sqlx-crud
  - s3-object-storage-and-streaming
projects:
  - 25_multi_tenancy
lastUpdated: "2026-12-17"
officialDocs:
  - title: PostgreSQL Row Security Policies (RLS)
    url: https://www.postgresql.org/docs/current/ddl-rowsecurity.html
  - title: AWS SaaS Lens - Tenant Isolation
    url: https://docs.aws.amazon.com/wellarchitected/latest/saas-lens/tenant-isolation.html
---

## 1. What Is It?

**Quick Explanation:** Multi-tenancy serves multiple isolated customer organizations ("tenants") from shared infrastructure. A fail-closed pooled design resolves `X-Tenant-ID` on every request, binds users (`(tenant, username)`), sessions (`(tenant, username)`), roles, and sequences per tenant, and separates tenant traffic from platform control-plane APIs (`X-Platform-Key`).

**Deep Dive:** The core invariant of multi-tenancy is that **no identity, token, ID lookup, or list query may cross a tenant boundary**. A user named `"alice"` in tenant `acme` and `"alice"` in tenant `globex` are completely distinct principals. Presenting an `acme` Bearer token with `X-Tenant-ID: globex` must fail closed (`401`), and suspending a tenant must immediately block active sessions (`403`) without destroying tenant data.

## 2. Why Does Rust Provide It?

Rust's composite map keys (`BTreeMap<(String, String), User>`), validated `TenantId` newtypes, and centralized gate pipelines (`resolve_tenant` → `authenticate` → `ensure_active` → `require_permission`) enforce tenant scoping systematically rather than leaving ad-hoc checks scattered in handlers.

## 3. When Should I Use It?

- B2B SaaS platforms, multi-org developer portals, white-label backends.
- **Pooled tenancy:** Cost-efficient shared tables/services with tenant-scoped keys and PostgreSQL RLS.
- **Dual-plane split:** Separate tenant data-plane auth (`Bearer` + `X-Tenant-ID`) from platform operator control-plane routes (`/platform/tenants` via `X-Platform-Key` or platform SSO).

## 4. When Should I Avoid It?

- Avoid relying solely on manually remembered `.filter(|a| a.tenant_id == tenant)` in SQL queries—back it with typed `TenantScope` wrappers and PostgreSQL Row-Level Security (RLS) so forgetting a `WHERE tenant_id = $1` clause fails closed.

## 5. Basic Syntax

```rust
fn authenticate_request(store: &Store, headers: &HeaderMap) -> Result<Principal, Response> {
    let tenant = resolve_tenant(store, headers)?;
    let principal = authenticate(store, headers, &tenant)?;
    ensure_active(store, &tenant)?;
    Ok(principal)
}
```

## 6. Detailed Syntax

- **Composite keys:** `BTreeMap<(String, String), User>` guarantees two tenants can both have `"alice"` without collision.
- **Distinct 404 vocabularies:** Tenant plane returns `"unknown tenant"`, while platform plane returns `"tenant not found"`.
- **Instant kill switch:** Keep sessions intact during `TenantStatus::Suspended` and reject at `ensure_active` (`403 "tenant suspended"`) so `activate_tenant` restores service seamlessly.

## 7. Practical Examples

### [Repository Excerpt] Fail-Closed Auth Pipeline & Scoped Queries (`lessons/25_multi_tenancy/src/main.rs#L358-L422, L487-L508`)

```rust
match store.sessions.get(token) {
    Some((token_tenant, username)) => {
        if token_tenant != tenant {
            return Err(error_response(
                StatusCode::UNAUTHORIZED,
                &format!("token not valid for tenant {tenant}"),
            ));
        }
        Ok(Principal {
            tenant: tenant.to_string(),
            username: username.clone(),
        })
    }
    None => Err(error_response(StatusCode::UNAUTHORIZED, "invalid or expired token")),
}

fn get_article(&self, tenant: &str, id: i64) -> Option<Article> {
    self.articles
        .iter()
        .find(|article| article.tenant_id == tenant && article.id == id)
        .cloned()
}
```

## 8. Line-by-Line Explanation

1. `resolve_tenant` → `authenticate` → `ensure_active` — Verifies the tenant exists, the token was issued specifically for *that* tenant, and the tenant is `Active`.
2. `article.tenant_id == tenant && article.id == id` — Ensures even sequential per-tenant IDs (`id = 1` in both `acme` and `globex`) never leak across worlds.

## 9. Common Mistakes

- **Noisy-neighbor lock contention (`25_multi_tenancy/src/main.rs:1629-1640`):** `login` holds the global `Mutex<Store>` across synchronous Argon2id `verify_password` (~50ms), meaning a login flood in one tenant freezes *all* other tenants! Always drop locks before `spawn_blocking` hashing.
- **Hardcoded `OPS_KEY` & non-constant-time comparison (`src/main.rs:55, 447`):** Use environment/IAM platform auth and constant-time equality (`subtle::ConstantTimeEq`) for static API keys.
- **Unbootstrapped new tenants (`src/main.rs:1793-1813`):** `create_tenant` doesn't validate `body.id` (allows blank/whitespace) or seed default roles/admin user.
- **Simplified single-role user (`src/main.rs:81`):** Lesson 25 reverts `User` to one `role: String` instead of Lesson 24's multi-role `BTreeSet<String>`.

## 10. Compiler Errors and Solutions

- **Composite tuple lookup ergonomics**: `store.users.get(&(tenant.to_string(), username.to_string()))` allocates two temporary `String`s—consider a `TenantUserKey<'a>` borrow adapter or structured Postgres `WHERE tenant_id = $1 AND username = $2` queries.

## 11. Best Practices

- Require a `TenantContext` extractor (`FromRequestParts`) that returns `(TenantId, Principal)` so repository methods *cannot* be called without a verified `TenantId`.
- Enforce PostgreSQL Row-Level Security (`CREATE POLICY tenant_isolation ...`) on all tenant tables as defense in depth.
- Isolate per-tenant rate limits (Lesson 21) and per-tenant S3 prefixes (`tenants/{tenant_id}/...`, Lesson 20).

## 12. Performance Considerations

- Avoid global locks across tenants; partition caches or rely on PostgreSQL connection pools + indexes on `(tenant_id, id)`.

## 13. Security Considerations

- Never trust an unverified JWT `tenant` claim without matching it against the resolved tenant context (`X-Tenant-ID`, subdomain, or path) and checking `TenantStatus::Active`.
- Audit cross-tenant access attempts (`401 token not valid for tenant`) as high-severity security signals.

## 14. Production-Quality Usage

- **Beginner-friendly:** `WHERE id = $1` without `tenant_id` (classic IDOR vulnerability!).
- **Idiomatic:** Centralized `authenticate_request` pipeline + composite `(tenant, username)` keys + `TenantStatus` kill switch.
- **Production-ready:** Typed `TenantId` newtype, Postgres RLS + `(tenant_id, id)` composite indexes, lock-free `spawn_blocking` Argon2id, constant-time platform auth, and per-tenant rate-limit quotas.

## 15. Related Topics

- [RBAC Authorization](/topics/rbac-authorization)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)
- [Redis Rate Limiting & Lua](/topics/redis-rate-limiting-and-lua)

## 16. Official Rust Documentation

- [PostgreSQL Row-Level Security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)
- [AWS SaaS Lens — Tenant Isolation](https://docs.aws.amazon.com/wellarchitected/latest/saas-lens/tenant-isolation.html)
