---
id: rbac-authorization
title: Role-Based Access Control (RBAC)
shortDescription: Data-driven roles and `resource:action` permissions (`BTreeMap`/`BTreeSet`), wildcard matching, effective permission union, and strict 401 vs 403 separation.
category: rust-backend-development
difficulty: advanced
tags:
  - rbac
  - authorization
  - permissions
  - 401
  - 403
  - BTreeSet
aliases:
  - roles and permissions
  - 401 vs 403
  - permission matching
prerequisites:
  - jwt-authentication-and-argon2
  - collections-vec-string-hashmap
related:
  - multi-tenancy-architecture
projects:
  - 24_rbac
lastUpdated: "2026-12-17"
officialDocs:
  - title: OWASP Authorization Cheat Sheet
    url: https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html
  - title: std::collections::BTreeSet
    url: https://doc.rust-lang.org/std/collections/struct.BTreeSet.html
---

## 1. What Is It?

**Quick Explanation:** Role-Based Access Control (RBAC) decouples permissions (`article:read`, `article:write`, `role:manage`) from user identities via named roles stored as runtime data (`BTreeMap`/`BTreeSet`). Route guards enforce **authentication** (`401 Unauthorized` — who are you?) before **authorization** (`403 Forbidden` — do your roles grant `required_permission`?).

**Deep Dive:** Hardcoding `if role == "admin"` inside route handlers forces code changes whenever new roles or fine-grained permissions are introduced. Modeling roles as runtime collections of `resource:action` strings—with wildcard matching (`*`, `resource:*`, `*:action`) and union aggregation across a user's assigned roles—lets operators manage roles dynamically via APIs without redeploying binaries.

## 2. Why Does Rust Provide It?

Rust's `BTreeMap` / `BTreeSet`, `split_once(':')`, and `Result<Principal, Response>` make permission evaluation deterministic, fast, and explicit at every handler entry point.

## 3. When Should I Use It?

- Multi-user SaaS APIs, admin panels, CMS/editorial workflows, enterprise platforms.
- Anytime permissions need runtime assignment, multi-role composition, or clear `401` vs `403` auditability.

## 4. When Should I Avoid It?

- Avoid hardcoding role names (`"editor"`, `"admin"`) in business handlers—check capability strings (`"article:write"`) instead.
- When ownership of a specific row matters ("can only delete *own* article"), combine RBAC (`article:delete_own`) with resource-level ownership checks (ABAC/ReBAC).

## 5. Basic Syntax

```rust
fn grants(granted: &str, required: &str) -> bool {
    let granted = if granted == "*" { "*:*" } else { granted };
    if granted == required {
        return true;
    }
    let Some((gr, ga)) = granted.split_once(':') else { return false; };
    let Some((rr, ra)) = required.split_once(':') else { return false; };
    (gr == "*" || gr == rr) && (ga == "*" || ga == ra)
}
```

## 6. Detailed Syntax

- **Effective permission union:** Collect all roles assigned to `username` into a `BTreeSet<String>` so duplicates deduplicate automatically in deterministic alphabetical order.
- **Strict 401 vs 403 contract:**
  - Missing/malformed/invalid token → `401 Unauthorized`
  - Valid token, missing required permission → `403 Forbidden` (`"missing permission: article:delete"`)

## 7. Practical Examples

### [Repository Excerpt] Wildcard Matcher, Union & Guard (`lessons/24_rbac/src/main.rs#L243-L266, L299-L335`)

```rust
fn require_permission(store: &Store, headers: &HeaderMap, permission: &str) -> Result<String, Response> {
    let username = authenticate(store, headers)?;
    if store.can(&username, permission) {
        Ok(username)
    } else {
        Err(error_response(
            StatusCode::FORBIDDEN,
            &format!("missing permission: {permission}"),
        ))
    }
}

impl Store {
    fn can(&self, username: &str, permission: &str) -> bool {
        self.granted(username).iter().any(|granted| grants(granted, permission))
    }

    fn granted(&self, username: &str) -> Vec<String> {
        let Some(role_names) = self.user_roles.get(username) else {
            return Vec::new();
        };
        let mut permissions = BTreeSet::new();
        for name in role_names {
            if let Some(role) = self.roles.get(name) {
                permissions.extend(role.permissions.iter().cloned());
            }
        }
        permissions.into_iter().collect()
    }
}
```

## 8. Line-by-Line Explanation

1. `granted.split_once(':')` — Safely splits `"article:*"` into `("article", "*")` without allocating a `Vec`.
2. `let username = authenticate(store, headers)?;` — Runs identity verification first; failures return `401` before permission checks run.
3. `BTreeSet::new()` — Deduplicates and deterministically orders effective permissions across multiple roles.

## 9. Common Mistakes

- **Holding `Mutex<Store>` across Argon2id verification (`24_rbac/src/main.rs:1055-1063`):** `login` locks `state.store` before calling synchronous `verify_password`, stalling every concurrent API request for ~50ms per login! Copy the user's password hash under a brief lock, drop the lock, verify via `spawn_blocking`, then re-lock to insert the session.
- **No session TTL / logout (`src/main.rs`):** Opaque 32-byte tokens never expire unless TTLs/revocation are added.
- **Unvalidated permission syntax:** `create_role` / `update_role_permissions` accept arbitrary strings without checking `resource:action` format.
- **Inconsistent Bearer trimming (`src/main.rs:286`):** `strip_prefix("Bearer ")` lacks `.trim()` (compare with Lesson 22).

## 10. Compiler Errors and Solutions

- **Borrowing `store` mutably while iterating**: Extract `granted()` into an owned `Vec<String>` or `BTreeSet` before mutating other store fields.

## 11. Best Practices

- Guard routes by permission (`"article:write"`), never by role name (`"editor"`).
- Log all role creation, deletion, and permission-assignment mutations to an audit trail.
- Validate permission strings against a known `Permission` enum or `resource:action` allowlist.

## 12. Performance Considerations

- `BTreeSet` lookups/unions are fast for typical role counts (5–50 permissions); for high-throughput paths, evaluate `grants()` lazily without allocating a `Vec<String>` per check (`can()` can iterate `user_roles` directly!).

## 13. Security Considerations

- Always fail closed (`false`) if a user has no roles, a role doesn't exist, or a permission string lacks `:`.
- Prevent privilege escalation: callers with `role:manage` shouldn't grant themselves `*` unless authorized as super-admin.

## 14. Production-Quality Usage

- **Beginner-friendly:** `if user.role == "admin" || user.role == "editor"` in handlers.
- **Idiomatic:** Data-driven `BTreeMap`/`BTreeSet` roles + `grants()` wildcard matcher + `require_permission` returning 401/403.
- **Production-ready:** Zero-allocation `can()` check, `spawn_blocking` password verification outside lock scopes, session TTLs, validated `Permission` registry, and audit logging.

## 15. Related Topics

- [Multi-Tenancy Architecture](/topics/multi-tenancy-architecture)
- [JWT Authentication & Argon2id](/topics/jwt-authentication-and-argon2)

## 16. Official Rust Documentation

- [Rust Standard Library — `BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
- [OWASP Authorization Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html)
