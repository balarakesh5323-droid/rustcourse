// ============================================================================
// Lesson 25 — Multi-tenancy: one binary, many worlds, every query scoped
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p multi_tenancy             # the guided tour
//     cargo run -p multi_tenancy -- --serve  # the real server
//
// NO containers needed — the store is in-memory (the TENANCY MODEL is the
// subject, storage is not), same call Lessons 23/24 made. Serve mode
// listens on http://127.0.0.1:3008.
//
// Concepts:
//   - identity is (tenant, username), NOT username: the same name is two
//     different principals — alice is admin in acme, viewer in globex
//   - the tenant rides in X-Tenant-ID on every request: missing -> 400,
//     unknown -> 404; production usually takes it from the SUBDOMAIN
//     (exercise 6)
//   - sessions are tenant-bound at issue: a token from one tenant can
//     never authenticate against another tenant (fail-closed 401)
//   - per-tenant everything: users, roles, articles, id sequences —
//     ("acme", 1) and ("globex", 1) are DIFFERENT articles
//   - pooled isolation: one store, every query carries its tenant filter —
//     exercise 1 forgets ONE filter and the worlds bleed together
//   - control plane vs data plane: /platform/* is keyed by its own
//     credential (X-Platform-Key); credentials do not cross planes
//   - suspension is a kill switch: suspend a tenant and EVERY request
//     from it fails closed (403) — sessions survive, access doesn't
//
// Lessons 22/23/24 built ONE world: login, articles, roles as data. This
// lesson adds the dimension every SaaS eventually needs: the tenant
// column. One binary, many worlds — and a fence around each one.
// ============================================================================

use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19/20/21/22/23/24)

/// The platform key — the CONTROL plane's credential, kept apart from
/// every tenant credential. A dev seed: serve mode prints it, the README
/// says so, and a real system would rotate it (mTLS / service tokens).
const OPS_KEY: &str = "ops-key";

// ============================================================================
// The domain types
// ============================================================================

/// A tenant — one customer's world. `status` is the kill switch:
/// Suspended means every request from that tenant fails closed (section 4).
#[derive(Serialize, Clone)]
struct Tenant {
    id: String,
    name: String,
    status: TenantStatus,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum TenantStatus {
    Active,
    Suspended,
}

/// A user — scoped to a tenant by the map KEY (see Store::users). One
/// password hash, one role NAME (the role lives in the tenant's roles map).
struct User {
    password_hash: String,
    role: String,
}

/// A role — Lesson 24's data-shaped role, now PER TENANT: globex's
/// "editor" is globex's own row, and globex has no "admin" at all.
#[derive(Clone)]
struct Role {
    name: String,
    permissions: BTreeSet<String>,
}

/// An article — Lessons 23/24's domain type, now with a tenant_id. The
/// id is a PER-TENANT sequence: the identity is (tenant_id, id), never
/// id alone — ("acme", 1) and ("globex", 1) are different articles.
#[derive(Serialize, Clone)]
struct Article {
    id: i64,
    tenant_id: String,
    title: String,
    body: String,
    tags: Vec<String>,
}

/// POST /login body.
#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

/// POST /articles body — same shape as Lessons 23/24.
#[derive(Deserialize)]
struct NewArticle {
    title: String,
    body: String,
    tags: Vec<String>,
}

/// POST /platform/tenants body: a new tenant is an id plus a name.
/// DATA again — the binary never heard of initech until the API says so.
#[derive(Deserialize)]
struct NewTenant {
    id: String,
    name: String,
}

/// One documented error shape for every failure path — the shape Lessons
/// 22/23/24 established: `{"error": "..."}`.
#[derive(Serialize)]
struct Error {
    error: String,
}

/// Who made this request: a username WITHIN a tenant. Never a bare
/// username — a username without its tenant is not an identity.
#[derive(Clone)]
struct Principal {
    tenant: String,
    username: String,
}

// ============================================================================
// The store — in-memory on purpose
// ============================================================================

/// The store: Lesson 18's `Arc<Mutex<T>>` in-memory pattern, same call as
/// Lessons 23/24 — the SUBJECT is the tenancy model, and a lesson that
/// needs containers to demo fences points the wrong way. (A real system
/// puts these maps in Postgres — Lesson 19's stack — with a tenant column
/// in every index; exercise 7 is the structural answer. The model below
/// is identical either way.)
#[derive(Clone)]
struct AppState {
    store: Arc<Mutex<Store>>,
}

struct Store {
    tenants: BTreeMap<String, Tenant>,
    /// (tenant_id, username) -> user. THE KEY IS THE LESSON: identity is
    /// (tenant, username), NOT username. ("acme", "alice") and
    /// ("globex", "alice") are two different users — the same name, two
    /// principals. (The username-only anti-pattern, as code: bottom.)
    users: BTreeMap<(String, String), User>,
    /// tenant_id -> (role name -> role). Roles are per-tenant data:
    /// globex's "editor" is globex's own row — and globex has NO "admin"
    /// at all, so nobody in globex can delete articles (section 4).
    roles: BTreeMap<String, BTreeMap<String, Role>>,
    /// session token -> (tenant_id, username). The token is bound to its
    /// tenant AT ISSUE: it can never authenticate against another tenant
    /// (section 4's fence, exercise 2).
    sessions: HashMap<String, (String, String)>,
    articles: Vec<Article>,
    /// Per-tenant id sequences: two tenants, two counters, neither knows
    /// about the other — so both can hold an "article 1", and the
    /// identity is ("acme", 1) vs ("globex", 1).
    next_id: BTreeMap<String, i64>,
}

impl AppState {
    fn seeded() -> Self {
        Self {
            store: Arc::new(Mutex::new(Store {
                tenants: BTreeMap::from([
                    (
                        "acme".to_string(),
                        Tenant {
                            id: "acme".to_string(),
                            name: "Acme Corp".to_string(),
                            status: TenantStatus::Active,
                        },
                    ),
                    (
                        "globex".to_string(),
                        Tenant {
                            id: "globex".to_string(),
                            name: "Globex Inc".to_string(),
                            status: TenantStatus::Active,
                        },
                    ),
                ]),
                users: seed_users(),
                roles: seed_roles(),
                sessions: HashMap::new(),
                articles: vec![
                    Article {
                        id: 1,
                        tenant_id: "acme".to_string(),
                        title: "Acme Q3 Roadmap".to_string(),
                        body: "What acme is building next quarter.".to_string(),
                        tags: vec!["roadmap".to_string()],
                    },
                    Article {
                        id: 1,
                        tenant_id: "globex".to_string(),
                        title: "Globex Security Policy".to_string(),
                        body: "Globex's rules, in globex's words.".to_string(),
                        tags: vec!["policy".to_string()],
                    },
                    Article {
                        id: 2,
                        tenant_id: "acme".to_string(),
                        title: "Acme Onboarding Guide".to_string(),
                        body: "For acme new hires. (globex has NO article 2 — that asymmetry is exercise 3's leak detector.)".to_string(),
                        tags: vec!["onboarding".to_string()],
                    },
                ],
                next_id: BTreeMap::from([("acme".to_string(), 3), ("globex".to_string(), 2)]),
            })),
        }
    }
}

/// Five seeded users across two tenants, argon2id-hashed (Lesson 22's
/// kdf). The hashes are computed ONCE per process and reused by every
/// seeded() call, so the tour stays fast. NOTE the two alices: same name,
/// same password, DIFFERENT principals — admin in acme, viewer in globex.
/// The passwords are dev seeds ("alice-password" etc.) — the README says
/// so, and serve mode prints them.
fn seed_users() -> BTreeMap<(String, String), User> {
    static HASHES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let hashes = HASHES.get_or_init(|| {
        ["alice", "bob", "carol", "dave"]
            .iter()
            .map(|name| ((*name).to_string(), hash_password(&format!("{name}-password"))))
            .collect()
    });
    let mut users = BTreeMap::new();
    for (tenant, name, role) in [
        ("acme", "alice", "admin"),
        ("acme", "bob", "editor"),
        ("acme", "carol", "viewer"),
        ("globex", "alice", "viewer"),
        ("globex", "dave", "editor"),
    ] {
        users.insert(
            (tenant.to_string(), name.to_string()),
            User {
                password_hash: hashes[name].clone(),
                role: role.to_string(),
            },
        );
    }
    users
}

/// Per-tenant roles — Lesson 24's data shapes, duplicated per tenant on
/// purpose. acme got the full set; globex NEVER HAD an admin — per-tenant
/// data, and the absence is as meaningful as the presence (section 4
/// demands it: nobody in globex can delete).
fn seed_roles() -> BTreeMap<String, BTreeMap<String, Role>> {
    let mut roles = BTreeMap::new();
    for (tenant, defs) in [
        (
            "acme",
            vec![
                ("admin", vec!["*"]),
                ("editor", vec!["article:read", "article:write"]),
                ("viewer", vec!["article:read"]),
            ],
        ),
        (
            "globex",
            vec![
                ("editor", vec!["article:read", "article:write"]),
                ("viewer", vec!["article:read"]),
            ],
        ),
    ] {
        let mut per_tenant = BTreeMap::new();
        for (name, permissions) in defs {
            per_tenant.insert(
                name.to_string(),
                Role {
                    name: name.to_string(),
                    permissions: permissions.into_iter().map(String::from).collect(),
                },
            );
        }
        roles.insert(tenant.to_string(), per_tenant);
    }
    roles
}

// ============================================================================
// The authorization engine — Lesson 24's matcher, unchanged
// ============================================================================

/// The matcher: does a GRANTED permission string cover a REQUIRED one?
/// Lesson 24's policy engine, VERBATIM — that lesson pinned its wildcard
/// semantics row by row; this lesson adds no new matcher, only a tenant
/// dimension to everything around it. Both sides are `resource:action`
/// strings: exact match wins, "*" is "*:*" spelled short, "article:*"
/// covers any action on that resource, "*:read" covers any resource's
/// read action.
fn grants(granted: &str, required: &str) -> bool {
    let granted = if granted == "*" { "*:*" } else { granted };
    if granted == required {
        return true;
    }
    let Some((granted_resource, granted_action)) = granted.split_once(':') else {
        return false;
    };
    let Some((required_resource, required_action)) = required.split_once(':') else {
        return false;
    };
    let resource_matches = granted_resource == "*" || granted_resource == required_resource;
    let action_matches = granted_action == "*" || granted_action == required_action;
    resource_matches && action_matches
}

/// Step 0 of every tenant-plane request: WHICH world is this? The tenant
/// id rides in X-Tenant-ID (production usually takes it from the
/// subdomain — exercise 6). Missing -> 400; unknown -> 404. Everything
/// downstream is scoped by the answer.
fn resolve_tenant(store: &Store, headers: &HeaderMap) -> Result<String, Response> {
    let Some(raw) = headers.get("x-tenant-id").and_then(|value| value.to_str().ok()) else {
        return Err(error_response(StatusCode::BAD_REQUEST, "X-Tenant-ID header required"));
    };
    let id = raw.to_string();
    // (exercise 5) the guard below is the only thing that rejects an
    // invented tenant id. Comment out the three lines and run — the
    // tour's unknown-tenant probe (section 2) gets 401 instead of 404:
    // -> assertion `left == right` failed
    //      left: 401
    //     right: 404
    // An accepted unknown tenant is an EMPTY WORLD that looks real: every
    // scoped query returns nothing, and nothing looks like success.
    if !store.tenants.contains_key(&id) {
        return Err(error_response(StatusCode::NOT_FOUND, "unknown tenant"));
    }
    Ok(id)
}

/// Step 1 of every protected request: token -> principal, WITHIN the
/// request's tenant. Three 401 stories: no credentials, unknown token,
/// and — the fence — a valid token from ANOTHER tenant. The last one
/// fails closed: identity does not travel between worlds.
fn authenticate(store: &Store, headers: &HeaderMap, tenant: &str) -> Result<Principal, Response> {
    let Some(value) = headers.get(header::AUTHORIZATION).and_then(|value| value.to_str().ok()) else {
        return Err(error_response(StatusCode::UNAUTHORIZED, "authentication required"));
    };
    let Some(token) = value.strip_prefix("Bearer ") else {
        return Err(error_response(StatusCode::UNAUTHORIZED, "authentication required"));
    };
    match store.sessions.get(token) {
        Some((token_tenant, username)) => {
            // (exercise 2) THE FENCE: the token's tenant must EQUAL the
            // request's tenant. Comment out the three-line check below
            // and run — the tour's cross-tenant probe (section 4) gets
            // 200 instead of 401:
            // -> assertion `left == right` failed
            //      left: 200
            //     right: 401
            // Without the check, acme's alice token opens globex's world:
            // the handler scopes by the HEADER's tenant, so the request
            // silently becomes "alice in globex" — and the tour's fence
            // probe gets 200. Identity does not travel between worlds.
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
}

/// Step 2: the kill switch. A suspended tenant fails closed on EVERY
/// tenant-plane request — login included. Sessions survive suspension;
/// ACCESS does not. That is the point: revoking a customer is one write
/// to the tenant row, not a hunt through every session token.
fn ensure_active(store: &Store, tenant: &str) -> Result<(), Response> {
    // (exercise 4) the kill switch: comment out the match arm's body
    // (make the whole match `=> Ok(())`) and run — the tour's suspension
    // probe (section 4) gets 200 instead of 403:
    // -> assertion `left == right` failed
    //      left: 200
    //     right: 403
    // A suspended tenant that keeps serving is not suspended — the
    // kill switch fails CLOSED or it is not a kill switch.
    match store.tenants.get(tenant) {
        Some(Tenant {
            status: TenantStatus::Suspended,
            ..
        }) => Err(error_response(StatusCode::FORBIDDEN, "tenant suspended")),
        _ => Ok(()),
    }
}

/// Steps 0+1+2 in one call — the whole gate before any permission check:
/// tenant (400/404), credentials (401 x3), kill switch (403).
fn authenticate_request(store: &Store, headers: &HeaderMap) -> Result<Principal, Response> {
    let tenant = resolve_tenant(store, headers)?;
    let principal = authenticate(store, headers, &tenant)?;
    ensure_active(store, &tenant)?;
    Ok(principal)
}

/// The gate PLUS the route's permission (403 path). The 403 body names
/// the missing permission — operability: an on-call engineer can fix the
/// grant from the error alone (Lesson 24's contract, unchanged).
fn require_permission(store: &Store, headers: &HeaderMap, permission: &str) -> Result<Principal, Response> {
    let principal = authenticate_request(store, headers)?;
    if store.can(&principal.tenant, &principal.username, permission) {
        Ok(principal)
    } else {
        Err(error_response(
            StatusCode::FORBIDDEN,
            &format!("missing permission: {permission}"),
        ))
    }
}

/// The platform plane's gate: its OWN credential (X-Platform-Key), kept
/// apart from every tenant credential. A tenant token on a /platform
/// route is just a request with no key: 401. Credentials do not cross
/// planes (section 5).
fn require_platform_key(headers: &HeaderMap) -> Result<(), Response> {
    let Some(value) = headers.get("x-platform-key").and_then(|value| value.to_str().ok()) else {
        return Err(error_response(StatusCode::UNAUTHORIZED, "platform key required"));
    };
    if value != OPS_KEY {
        return Err(error_response(StatusCode::UNAUTHORIZED, "invalid platform key"));
    }
    Ok(())
}

impl Store {
    /// May this user (within this tenant) perform the action? Lesson
    /// 24's matcher, scoped: the user's role is looked up in THEIR
    /// tenant's roles map, and the granted strings run through grants().
    fn can(&self, tenant: &str, username: &str, permission: &str) -> bool {
        self.granted(tenant, username)
            .iter()
            .any(|granted| grants(granted, permission))
    }

    /// The user's effective permissions: their role's permission strings
    /// from THEIR tenant's roles map, sorted. What GET /me shows — the
    /// honest list the matcher sees. (Two alices, two answers: section 3.)
    fn granted(&self, tenant: &str, username: &str) -> Vec<String> {
        let Some(user) = self.users.get(&(tenant.to_string(), username.to_string())) else {
            return Vec::new();
        };
        let Some(role) = self.roles.get(tenant).and_then(|roles| roles.get(&user.role)) else {
            return Vec::new();
        };
        role.permissions.iter().cloned().collect()
    }

    /// THE SCOPED READ — the pooled-isolation pattern in one line: the
    /// WHERE tenant_id = ? equivalent. (exercise 1) delete the filter
    /// (`|article| article.tenant_id == tenant`) and run — the tour's
    /// first list probe (section 3) sees EVERY world's articles:
    /// -> assertion `left == right` failed
    ///      left: 3
    ///     right: 2
    /// (acme's list grows to THREE — globex's article bleeds in. One
    ///  forgotten filter, and every tenant sees every world; the count
    ///  assert is where the tour halts, and globex's list probe would
    ///  fail next. Exercise 7 is the structural answer.)
    fn list_articles(&self, tenant: &str) -> Vec<Article> {
        self.articles
            .iter()
            .filter(|article| article.tenant_id == tenant)
            .cloned()
            .collect()
    }

    /// Scoped get-by-id: (tenant, id) is the identity — never id alone.
    /// (exercise 3) delete the `article.tenant_id == tenant` part of the
    /// find closure and run — the tour halts in section 1, before any
    /// HTTP:
    /// -> panicked at ...: the same id names different articles in different worlds
    /// (skip that assertion, and section 3's globex GET /articles/1
    ///  probe is handed ACME's article 1: left: String("Acme Q3 Roadmap"),
    ///  right: String("Globex Security Policy"))
    fn get_article(&self, tenant: &str, id: i64) -> Option<Article> {
        self.articles
            .iter()
            .find(|article| article.tenant_id == tenant && article.id == id)
            .cloned()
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

    two_worlds_one_name();
    login_binds_the_tenant().await;
    same_id_different_worlds().await;
    the_fences_fail_closed().await;
    the_control_plane().await;
    the_contract_sweep().await;
    capstone();

    println!("That's the whole loop: resolve the tenant -> bind the credential ->");
    println!("scope EVERY query -> fence the edges fail-closed -> run a control plane");
    println!("beside the data plane. One binary, many worlds:");
    println!("    cargo run -p multi_tenancy -- --serve   then  http://127.0.0.1:3008");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// SERVE MODE — `cargo run -p multi_tenancy -- --serve`. The same router
/// as the tour, on a real socket at http://127.0.0.1:3008. Ctrl-C to
/// stop. No containers, no setup.
async fn serve_for_real() {
    let state = AppState::seeded();
    let app = build_app(state);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3008").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3008: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (multi-tenancy: one binary, many worlds) ==");
    println!();
    println!("  TENANT PLANE — every request carries  X-Tenant-ID");
    println!("  POST   /login                       X-Tenant-ID          (200 / 400 / 401 / 403 / 404)");
    println!("  GET    /me                          X-Tenant-ID + token  (200)");
    println!("  GET    /articles                    article:read         (200)");
    println!("  POST   /articles                    article:write        (201 / 403)");
    println!("  GET    /articles/{{id}}               article:read         (200 / 404)");
    println!("  DELETE /articles/{{id}}               article:delete       (204 / 403 / 404)");
    println!("  GET    /roles                       any valid token      (200)");
    println!();
    println!("  PLATFORM PLANE — keyed by  X-Platform-Key,  no tenant");
    println!("  GET    /platform/tenants                          (200 / 401)");
    println!("  POST   /platform/tenants                          (201 / 409 / 401)");
    println!("  POST   /platform/tenants/{{id}}/suspend             (204 / 404 / 401)");
    println!("  POST   /platform/tenants/{{id}}/activate            (204 / 404 / 401)");
    println!();
    println!("  seeded logins (dev seeds — the README says so):");
    println!("    tenant acme:    alice / alice-password   admin  (*)");
    println!("                    bob   / bob-password     editor");
    println!("                    carol / carol-password   viewer");
    println!("    tenant globex:  alice / alice-password   viewer  (same name, DIFFERENT principal!)");
    println!("                    dave  / dave-password    editor");
    println!("    globex has NO admin role — nobody in globex can delete articles.");
    println!();
    println!("  platform key (dev seed):  ops-key   ->  X-Platform-Key: ops-key");
    println!();
    println!("  try it:  POST /login with X-Tenant-ID, then send BOTH headers");
    println!("  on every tenant-plane route. Suspend globex from the platform");
    println!("  plane and watch its users fail closed — no restart, no redeploy.");
    println!();

    axum::serve(listener, app).await.expect("serve until Ctrl-C");
}

// ============================================================================
// Section 1 — two worlds, one name
// ============================================================================

/// The seeded world, printed exactly as the API will see it — and the
/// asserts that pin the two facts the whole lesson hangs on: alice is
/// TWO different principals, and article id 1 names TWO different
/// articles. Everything after this section is plumbing around those.
fn two_worlds_one_name() {
    println!("== 1. The seeded world: two tenants, one name ==");

    let state = AppState::seeded();
    let store = state.store.lock().expect("store lock");

    println!("  seeded tenants:");
    for (id, tenant) in &store.tenants {
        let users = store.users.keys().filter(|(t, _)| t == id).count();
        let articles = store.list_articles(id).len();
        println!(
            "    {:<7} {:<11} {:<9} {} users   {} article{}",
            id,
            tenant.name,
            format!("{:?}", tenant.status).to_lowercase(),
            users,
            articles,
            if articles == 1 { "" } else { "s" }
        );
    }
    println!();

    println!("  seeded users — the store's KEY is (tenant, username), not username:");
    for ((tenant, username), user) in &store.users {
        println!(
            "    ({tenant:<6} {username:<6}) role: {:<7} permissions: {}",
            user.role,
            store.granted(tenant, username).join(", ")
        );
    }
    println!();

    println!("  seeded articles — per-tenant sequences; (\"acme\", 1) and (\"globex\", 1)");
    println!("  are DIFFERENT articles, and globex has no article 2 at all:");
    for article in &store.articles {
        println!("    ({:<6} {}) {}", article.tenant_id, article.id, article.title);
    }
    println!();

    // The tour asserts its own story (the house rule since Lesson 19).
    for tenant in ["acme", "globex"] {
        assert_eq!(
            store.tenants[tenant].status,
            TenantStatus::Active,
            "both seeded tenants start active"
        );
    }

    assert_eq!(
        store.granted("acme", "alice"),
        vec!["*".to_string()],
        "alice is admin in acme"
    );
    assert_eq!(
        store.granted("globex", "alice"),
        vec!["article:read".to_string()],
        "the same name, two principals: alice is only a VIEWER in globex"
    );
    assert!(
        store.can("acme", "alice", "article:delete"),
        "acme's alice (admin = *) can delete"
    );
    assert!(
        !store.can("globex", "alice", "article:delete"),
        "globex's alice (viewer) cannot — same name, different powers"
    );
    assert!(
        store.get_article("acme", 1).unwrap().title != store.get_article("globex", 1).unwrap().title,
        "the same id names different articles in different worlds"
    );
    assert!(
        !store.roles["globex"].contains_key("admin"),
        "globex NEVER HAD an admin role — per-tenant data, absence included"
    );
    println!("  (assertions passed: two alices, two powers; one id, two articles;");
    println!("   globex has no admin — the seeded world, pinned)");
    println!();

    println!("  the anti-pattern, as code (bottom of this file): a map keyed by");
    println!("  username ALONE. It collapses the two alices into ONE entry — and");
    println!("  which alice it finds is decided by the map's ordering, not by the");
    println!("  request. That is the first multi-tenant bug every team meets.");
    println!();
}

// ============================================================================
// Section 2 — login: the tenant is part of the credential
// ============================================================================

/// Login gains a tenant dimension: X-Tenant-ID rides along (missing ->
/// 400, unknown -> 404), the password is verified WITHIN that tenant
/// (Lesson 22's argon2id, unchanged), and the issued token is BOUND to
/// the tenant — sessions map token -> (tenant, username). The same name
/// logging in twice gets two tokens for two different worlds.
async fn login_binds_the_tenant() {
    println!("== 2. Login: the tenant is part of the credential ==");

    let app = build_app(AppState::seeded());

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "alice", "password": "alice-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({"error": "X-Tenant-ID header required"}));
    println!("  no X-Tenant-ID header        -> 400 X-Tenant-ID header required");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "nowhere")],
        json_body(json!({"username": "alice", "password": "alice-password"})),
    )
    .await;
    // (exercise 5) accept unknown tenants (see resolve_tenant) — this
    // probe is where the tour notices: it gets 401 (the empty world has
    // no alice) instead of 404.
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "unknown tenant"}));
    println!("  X-Tenant-ID: nowhere         -> 404 unknown tenant");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "acme")],
        json_body(json!({"username": "alice", "password": "WRONG"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "acme")],
        json_body(json!({"username": "ghost", "password": "whatever"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));
    println!("  wrong password AND unknown user -> the SAME 401 body (no enumeration)");

    let acme_token = login_token(app.clone(), "acme", "alice").await;
    assert_eq!(
        acme_token.len(),
        64,
        "a session token must carry real entropy (32 bytes from OsRng)"
    );

    let globex_token = login_token(app.clone(), "globex", "alice").await;
    assert_ne!(
        acme_token, globex_token,
        "the two alices must get different tokens — two logins, two worlds"
    );
    println!("  alice in acme   -> 200, token bound to (acme, alice)");
    println!("  alice in globex -> 200, token bound to (globex, alice) — SAME name,");
    println!("                     DIFFERENT token, DIFFERENT world");
    println!();
}

// ============================================================================
// Section 3 — same id, different worlds
// ============================================================================

/// Every read is scoped: the list carries the tenant filter, get-by-id
/// looks up (tenant, id), and /me answers with the principal's OWN
/// world's permissions. The two alices get different answers to the same
/// question; the same article id names different articles; and an id
/// one world has but the other doesn't 404s — visibly, per request.
async fn same_id_different_worlds() {
    println!("== 3. Same id, different worlds: every query is scoped ==");

    let app = build_app(AppState::seeded());
    let acme_alice = login_token(app.clone(), "acme", "alice").await;
    let globex_alice = login_token(app.clone(), "globex", "alice").await;
    let (acme_auth, globex_auth) = (bearer(&acme_alice), bearer(&globex_alice));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", &acme_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["permissions"], json!(["*"]));
    assert_eq!(body["tenant"], json!("acme"));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", &globex_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["permissions"], json!(["article:read"]));
    assert_eq!(body["tenant"], json!("globex"));
    println!("  the two alices' /me -> [\"*\"] vs [\"article:read\"] — same name, two principals");

    // (exercise 1) forget the list filter (see Store::list_articles) —
    // THIS probe is where the tour notices: acme's list grows to 3 and
    // the count assertion panics (left: 3, right: 2).
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 2);
    println!("  acme   GET /articles -> 200 (2 articles — acme's own)");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &globex_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 1);
    println!("  globex GET /articles -> 200 (1 article — globex's own; smaller tenant)");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/1",
        &[("authorization", &acme_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], json!("Acme Q3 Roadmap"));

    // (exercise 3) leak the get-by-id (see Store::get_article) — the
    // tour halts EARLIER, in section 1 ("the same id names different
    // articles"); skip that assertion and THIS probe is handed ACME's
    // article 1, and the title assertion panics.
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/1",
        &[("authorization", &globex_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], json!("Globex Security Policy"));
    println!("  article id 1 -> \"Acme Q3 Roadmap\" in acme, \"Globex Security Policy\" in globex");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/2",
        &[("authorization", &globex_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "article not found"}));
    println!("  globex GET /articles/2 -> 404 (acme HAS a 2 — globex's world simply ends there)");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/roles",
        &[("authorization", &acme_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let acme_roles = role_names(&body);
    assert_eq!(acme_roles, vec!["admin", "editor", "viewer"]);

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/roles",
        &[("authorization", &globex_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let globex_roles = role_names(&body);
    assert_eq!(globex_roles, vec!["editor", "viewer"]);
    println!("  GET /roles -> acme: [admin, editor, viewer]   globex: [editor, viewer]");
    println!("  (globex never had an admin — per-tenant data, and the gap is real)");
    println!();
}

// ============================================================================
// Section 4 — the fences: fail closed, everywhere
// ============================================================================

/// The lesson's fence line, one probe per fence: a cross-tenant token
/// is a 401 (identity does not travel), writes land in the WRITER's
/// sequence (two tenants, two counters), and suspension flips a whole
/// world off — every request from it fails closed, login included —
/// while the OTHER tenant never notices.
async fn the_fences_fail_closed() {
    println!("== 4. The fences: fail closed, everywhere ==");

    let app = build_app(AppState::seeded());
    let acme_alice = login_token(app.clone(), "acme", "alice").await;
    let acme_bob = login_token(app.clone(), "acme", "bob").await;
    let acme_carol = login_token(app.clone(), "acme", "carol").await;
    let globex_alice = login_token(app.clone(), "globex", "alice").await;
    let globex_dave = login_token(app.clone(), "globex", "dave").await;
    let (acme_alice_auth, acme_bob_auth, acme_carol_auth) =
        (bearer(&acme_alice), bearer(&acme_bob), bearer(&acme_carol));
    let (globex_alice_auth, globex_dave_auth) = (bearer(&globex_alice), bearer(&globex_dave));

    // THE FENCE: acme's alice token, presented to globex's world.
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    // (exercise 2) drop the fence (see authenticate) — THIS probe is
    // where the tour notices: it gets 200 (globex's articles!) instead
    // of 401.
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "token not valid for tenant globex"}));
    println!("  acme's alice token + X-Tenant-ID: globex -> 401 (identity does not travel)");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "token not valid for tenant acme"}));
    println!("  globex's dave token  + X-Tenant-ID: acme  -> 401 (the fence cuts both ways)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &acme_carol_auth), ("x-tenant-id", "acme")],
        json_body(json!({"title": "overreach", "body": "x", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:write"}));
    println!("  carol@acme (viewer)  POST /articles        -> 403 (Lesson 24's gate, scoped)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &acme_bob_auth), ("x-tenant-id", "acme")],
        json_body(json!({"title": "bob's acme take", "body": "y", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(3));
    println!("  bob@acme (editor)    POST /articles        -> 201 id=3 (acme's sequence)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        json_body(json!({"title": "dave's globex note", "body": "z", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(2));
    println!("  dave@globex (editor) POST /articles        -> 201 id=2 (globex's OWN sequence)");

    // Two sequences, two worlds: id 2 now exists in BOTH — as different
    // articles. Neither tenant's counter knows about the other.
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/2",
        &[("authorization", &globex_alice_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], json!("dave's globex note"));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/2",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], json!("Acme Onboarding Guide"));
    println!("  id 2 is dave's note in globex AND the onboarding guide in acme — same id, two worlds");

    // THE KILL SWITCH: ops suspends globex from the platform plane, and
    // globex's world fails closed — existing tokens AND new logins.
    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/globex/suspend",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    // (exercise 4) skip the kill switch (see ensure_active) — THIS probe
    // is where the tour notices: it gets 200 instead of 403.
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "tenant suspended"}));
    println!("  ops suspends globex -> dave's EXISTING token -> 403 tenant suspended");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "globex")],
        json_body(json!({"username": "dave", "password": "dave-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "tenant suspended"}));
    println!("  ops suspends globex -> dave's login ATTEMPT -> 403 (even login fails closed)");

    let (status, _) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_bob_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    println!("  ...and acme never notices: bob's GET /articles -> 200 (isolation of lifecycle ops)");

    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/globex/activate",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    println!("  ops re-activates -> dave -> 200 again. Sessions survived; ACCESS did not.");
    println!();
}

// ============================================================================
// Section 5 — the control plane: a second door, keyed differently
// ============================================================================

/// The platform plane: tenant lifecycle (list, provision, suspend,
/// activate) behind its OWN credential. Two rules get demanded here:
/// credentials do not cross planes (a tenant token is just "no key" on
/// /platform/*), and provisioning is DATA again — initech is a tenant
/// that did not exist when the binary was compiled.
async fn the_control_plane() {
    println!("== 5. The control plane: a second door, keyed differently ==");

    let app = build_app(AppState::seeded());

    let (status, body) = show(app.clone(), Method::GET, "/platform/tenants", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "platform key required"}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/platform/tenants",
        &[("x-platform-key", "guess-me")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid platform key"}));

    // A tenant credential on the platform plane: no key, so just "no key".
    let acme_alice = login_token(app.clone(), "acme", "alice").await;
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/platform/tenants",
        &[("authorization", &bearer(&acme_alice)), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "platform key required"}));
    println!("  no key / wrong key / a TENANT token -> 401 (credentials do not cross planes)");

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/platform/tenants",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ids: Vec<&str> = body["tenants"]
        .as_array()
        .expect("tenants is an array")
        .iter()
        .filter_map(|tenant| tenant["id"].as_str())
        .collect();
    assert_eq!(ids, vec!["acme", "globex"]);
    println!("  ops key -> 200: acme (active), globex (active) — with users/articles counts");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/platform/tenants",
        &[("x-platform-key", OPS_KEY)],
        json_body(json!({"id": "initech", "name": "Initech"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["status"], json!("active"));
    println!("  POST /platform/tenants {{initech}} -> 201 — a tenant that did not exist");
    println!("                     at compile time (Lesson 24's argument, one plane over)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/platform/tenants",
        &[("x-platform-key", OPS_KEY)],
        json_body(json!({"id": "initech", "name": "Initech"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"error": "tenant already exists"}));
    println!("  POST again -> 409 tenant already exists");

    // initech is a provisioned SHELL: no users yet, so nobody can log in.
    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "initech")],
        json_body(json!({"username": "alice", "password": "alice-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));
    println!("  login in initech -> 401 — a shell tenant has no users (provisioning users");
    println!("                     is exercise 6's neighbor; the fence holds meanwhile)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/platform/tenants/ghost/suspend",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "tenant not found"}));

    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/initech/suspend",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/initech/activate",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    println!("  suspend/activate ghost -> 404 tenant not found; initech -> 204, 204");
    println!();
}

// ============================================================================
// Section 6 — the contract sweep: every route, every status, one session
// ============================================================================

/// The contract sweep (the house rule since Lesson 19: the tour asserts
/// its own story). One fresh app, one continuous session — the exact
/// sequence the README's curl walkthrough and the smoke test run against
/// serve mode. Every route gets visited; every status the API can return
/// gets demanded, with the exact documented bodies: 200, 201, 204, 400,
/// 401 (x6 kinds), 403 (x2 kinds), 404 (x3 kinds), 409.
async fn the_contract_sweep() {
    println!("== 6. The contract sweep: every route, every status, one session ==");

    let app = build_app(AppState::seeded());

    // 400 + 404 + 401 (bad credentials) on login
    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "alice", "password": "alice-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, json!({"error": "X-Tenant-ID header required"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "nowhere")],
        json_body(json!({"username": "alice", "password": "alice-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "unknown tenant"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "acme")],
        json_body(json!({"username": "carol", "password": "WRONG"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));

    // the session: five logins across two tenants
    let acme_alice = login_token(app.clone(), "acme", "alice").await;
    let acme_bob = login_token(app.clone(), "acme", "bob").await;
    let acme_carol = login_token(app.clone(), "acme", "carol").await;
    let globex_alice = login_token(app.clone(), "globex", "alice").await;
    let globex_dave = login_token(app.clone(), "globex", "dave").await;
    let (acme_alice_auth, acme_bob_auth, acme_carol_auth) =
        (bearer(&acme_alice), bearer(&acme_bob), bearer(&acme_carol));
    let (globex_alice_auth, globex_dave_auth) = (bearer(&globex_alice), bearer(&globex_dave));
    println!("  logged in: alice/bob/carol @ acme, alice/dave @ globex");

    // 401 x3 kinds on the data plane
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "authentication required"}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &bearer("alice")), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid or expired token"}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "token not valid for tenant globex"}));

    // 200 + 403 (permission) on the data plane
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_carol_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 2);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &acme_carol_auth), ("x-tenant-id", "acme")],
        json_body(json!({"title": "overreach", "body": "x", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:write"}));

    // 201 x2 (two sequences), then the same-id-two-worlds check
    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &acme_bob_auth), ("x-tenant-id", "acme")],
        json_body(json!({"title": "bob's acme take", "body": "y", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(3));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        json_body(json!({"title": "dave's globex note", "body": "z", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(2));

    let (_, acme_two) = show(
        app.clone(),
        Method::GET,
        "/articles/2",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    let (_, globex_two) = show(
        app.clone(),
        Method::GET,
        "/articles/2",
        &[("authorization", &globex_alice_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(acme_two["title"], json!("Acme Onboarding Guide"));
    assert_eq!(globex_two["title"], json!("dave's globex note"));

    // 403 (delete) — globex has NO admin, so nobody there can delete
    let (status, body) = show(
        app.clone(),
        Method::DELETE,
        "/articles/1",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:delete"}));

    let (status, _) = hit(
        app.clone(),
        &Method::DELETE,
        "/articles/3",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // 404 (article)
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles/999",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "article not found"}));

    // 200 (roles, scoped) + /me (both alices)
    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/roles",
        &[("authorization", &acme_carol_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(role_names(&body), vec!["admin", "editor", "viewer"]);

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/roles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(role_names(&body), vec!["editor", "viewer"]);

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", &acme_alice_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"tenant": "acme", "username": "alice", "permissions": ["*"]}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/me",
        &[("authorization", &globex_alice_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"tenant": "globex", "username": "alice", "permissions": ["article:read"]})
    );

    // 403 (suspended) x2 + isolation + re-activation
    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/globex/suspend",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &globex_dave_auth), ("x-tenant-id", "globex")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "tenant suspended"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[("x-tenant-id", "globex")],
        json_body(json!({"username": "dave", "password": "dave-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "tenant suspended"}));

    let (status, _) = show(
        app.clone(),
        Method::GET,
        "/articles",
        &[("authorization", &acme_bob_auth), ("x-tenant-id", "acme")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = hit(
        app.clone(),
        &Method::POST,
        "/platform/tenants/globex/activate",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // the platform plane: 401 x2 kinds, 409, 404 (tenant not found)
    let (status, body) = show(app.clone(), Method::GET, "/platform/tenants", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "platform key required"}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/platform/tenants",
        &[("x-platform-key", "guess-me")],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid platform key"}));

    let (status, body) = show(
        app.clone(),
        Method::GET,
        "/platform/tenants",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["tenants"].as_array().map_or(0, Vec::len), 2);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/platform/tenants",
        &[("x-platform-key", OPS_KEY)],
        json_body(json!({"id": "acme", "name": "Acme Corp"})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"error": "tenant already exists"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/platform/tenants/ghost/suspend",
        &[("x-platform-key", OPS_KEY)],
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "tenant not found"}));

    println!();
    println!("  every route visited; every status demanded: 200, 201, 204, 400, 401 (x6 kinds),");
    println!("  403 (x2 kinds), 404 (x3 kinds), 409 — each with its exact documented body.");
    println!();
}

// ============================================================================
// Section 7 — capstone: one binary, many worlds
// ============================================================================

/// No requests here — sections 2-6 already ran them. This is the map:
/// two planes, two credentials, and the fence line that keeps N worlds
/// apart inside ONE binary.
fn capstone() {
    println!("== 7. Capstone: one binary, many worlds ==");
    println!("  TENANT PLANE (X-Tenant-ID on every request)");
    println!("  POST   /login                  X-Tenant-ID        -> 200 / 400 / 401 / 403 / 404");
    println!("  GET    /me                     X-Tenant-ID + token -> 200 {{tenant, username, permissions}}");
    println!("  GET    /articles               article:read       -> 200 [Article] (scoped)");
    println!("  POST   /articles               article:write      -> 201 (per-tenant id)");
    println!("  GET    /articles/{{id}}          article:read       -> 200 / 404 (scoped)");
    println!("  DELETE /articles/{{id}}          article:delete     -> 204 / 404 (scoped)");
    println!("  GET    /roles                  any valid token    -> 200 (scoped)");
    println!("  PLATFORM PLANE (X-Platform-Key, no tenant)");
    println!("  GET    /platform/tenants                          -> 200 / 401");
    println!("  POST   /platform/tenants                          -> 201 / 409 / 401");
    println!("  POST   /platform/tenants/{{id}}/suspend             -> 204 / 404 / 401");
    println!("  POST   /platform/tenants/{{id}}/activate            -> 204 / 404 / 401");
    println!();
    println!("  the fences, all fail-closed:");
    println!("    no tenant header  -> 400     unknown tenant     -> 404");
    println!("    cross-tenant token -> 401    missing permission -> 403");
    println!("    suspended tenant -> 403      bad credentials    -> 401");
    println!();
    println!("  one binary, many worlds: the tenant id is in every query, every");
    println!("  session, every id sequence. Forget ONE filter (exercise 1) and");
    println!("  the worlds bleed together — the structural answers (exercise 7:");
    println!("  RLS, schema-per-tenant) make the fence the DATABASE's job, and");
    println!("  subdomain resolution (exercise 6) moves the tenant out of a");
    println!("  header and into the hostname itself.");
    println!();
    println!("  the same router, on a real socket: cargo run -p multi_tenancy -- --serve");
    println!();
}

// ============================================================================
// The API — router and handlers
// ============================================================================

/// Build the router — one place, both modes (tour oneshots + serve). Two
/// planes, two credentials: the tenant plane (X-Tenant-ID + Bearer) and
/// the platform plane (X-Platform-Key). Credentials do not cross planes.
fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/articles", get(list_articles).post(create_article))
        .route("/articles/{id}", get(get_article).delete(delete_article))
        .route("/roles", get(list_roles))
        .route("/platform/tenants", get(list_tenants).post(create_tenant))
        .route("/platform/tenants/{id}/suspend", post(suspend_tenant))
        .route("/platform/tenants/{id}/activate", post(activate_tenant))
        .with_state(state)
}

/// POST /login — the tenant rides in X-Tenant-ID (missing -> 400,
/// unknown -> 404, suspended -> 403), the password is verified WITHIN
/// that tenant (Lesson 22's argon2id), and the issued token is BOUND to
/// the tenant. ONE error body for wrong password and unknown user:
/// telling them apart would let anyone enumerate accounts.
async fn login(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<Credentials>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    let tenant = match resolve_tenant(&store, &headers) {
        Ok(tenant) => tenant,
        Err(response) => return response,
    };
    if let Err(response) = ensure_active(&store, &tenant) {
        return response;
    }
    let credentials_ok = store
        .users
        .get(&(tenant.clone(), body.username.clone()))
        .is_some_and(|user| verify_password(&body.password, &user.password_hash));
    if !credentials_ok {
        return error_response(StatusCode::UNAUTHORIZED, "invalid username or password");
    }
    let token = random_hex(32);
    store.sessions.insert(token.clone(), (tenant.clone(), body.username.clone()));
    (
        StatusCode::OK,
        Json(json!({"token": token, "username": body.username, "tenant": tenant})),
    )
        .into_response()
}

/// GET /me — any valid token, no permission needed: seeing YOUR OWN
/// principal (tenant + username + effective permissions) is
/// self-service, and the first place to look when "why am I not alice?"
/// comes up. The two alices get different answers — section 3.
async fn me(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    let principal = match authenticate_request(&store, &headers) {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    let permissions = store.granted(&principal.tenant, &principal.username);
    Json(json!({
        "tenant": principal.tenant,
        "username": principal.username,
        "permissions": permissions,
    }))
    .into_response()
}

/// GET /articles — demands article:read; the LIST is scoped: only the
/// request's tenant's articles (exercise 1 is the forgotten filter).
async fn list_articles(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    let principal = match require_permission(&store, &headers, "article:read") {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    Json(store.list_articles(&principal.tenant)).into_response()
}

/// GET /articles/{id} — demands article:read; the lookup is
/// (tenant, id), never id alone (exercise 3 is the forgotten filter).
async fn get_article(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    let store = state.store.lock().expect("store lock");
    let principal = match require_permission(&store, &headers, "article:read") {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    match store.get_article(&principal.tenant, id) {
        Some(article) => Json(article).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// POST /articles — demands article:write; the id comes from the
/// TENANT's sequence, so two tenants can both hold an "article 2".
async fn create_article(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<NewArticle>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    let principal = match require_permission(&store, &headers, "article:write") {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    let next = store.next_id.entry(principal.tenant.clone()).or_insert(1);
    let id = *next;
    *next += 1;
    let article = Article {
        id,
        tenant_id: principal.tenant,
        title: body.title,
        body: body.body,
        tags: body.tags,
    };
    store.articles.push(article.clone());
    let location = format!("/articles/{id}");
    (
        StatusCode::CREATED,
        [(header::LOCATION, location.as_str())],
        Json(article),
    )
        .into_response()
}

/// DELETE /articles/{id} — demands article:delete; scoped like every
/// other query: 204 when THIS tenant's article is gone, 404 otherwise.
async fn delete_article(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    let principal = match require_permission(&store, &headers, "article:delete") {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    match store
        .articles
        .iter()
        .position(|article| article.tenant_id == principal.tenant && article.id == id)
    {
        Some(position) => {
            store.articles.remove(position);
            StatusCode::NO_CONTENT.into_response()
        }
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// GET /roles — any valid token; the roles are the TENANT's own (globex
/// shows [editor, viewer] — no admin — and acme shows all three).
async fn list_roles(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    let principal = match authenticate_request(&store, &headers) {
        Ok(principal) => principal,
        Err(response) => return response,
    };
    let roles: Vec<Value> = store
        .roles
        .get(&principal.tenant)
        .map(|roles| {
            roles
                .values()
                .map(|role| json!({"name": role.name, "permissions": role.permissions}))
                .collect()
        })
        .unwrap_or_default();
    Json(json!({"roles": roles})).into_response()
}

/// GET /platform/tenants — the platform plane: ops key, no tenant.
/// Counts included: the control plane sees the SHAPE of every world.
async fn list_tenants(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    if let Err(response) = require_platform_key(&headers) {
        return response;
    }
    let tenants: Vec<Value> = store
        .tenants
        .values()
        .map(|tenant| {
            json!({
                "id": tenant.id,
                "name": tenant.name,
                "status": tenant.status,
                "users": store.users.keys().filter(|(t, _)| *t == tenant.id).count(),
                "articles": store.list_articles(&tenant.id).len(),
            })
        })
        .collect();
    Json(json!({"tenants": tenants})).into_response()
}

/// POST /platform/tenants — provision a new tenant: a shell with its own
/// (empty) id sequence. 201 on success, 409 when the id is taken. DATA
/// again: initech did not exist when the binary was compiled.
async fn create_tenant(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<NewTenant>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_platform_key(&headers) {
        return response;
    }
    if store.tenants.contains_key(&body.id) {
        return error_response(StatusCode::CONFLICT, "tenant already exists");
    }
    store.next_id.entry(body.id.clone()).or_insert(1);
    let tenant = Tenant {
        id: body.id,
        name: body.name,
        status: TenantStatus::Active,
    };
    store.tenants.insert(tenant.id.clone(), tenant.clone());
    (
        StatusCode::CREATED,
        Json(json!({"id": tenant.id, "name": tenant.name, "status": "active"})),
    )
        .into_response()
}

/// POST /platform/tenants/{id}/suspend — the kill switch: every request
/// from this tenant now fails closed (403), login included. 204, or 404
/// when the tenant is unknown (the platform plane's OWN 404 vocabulary:
/// "tenant not found", not the tenant plane's "unknown tenant").
async fn suspend_tenant(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    set_tenant_status(state, headers, id, TenantStatus::Suspended)
}

/// POST /platform/tenants/{id}/activate — reverse the kill switch.
/// Sessions that survived suspension work again; access resumes.
async fn activate_tenant(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    set_tenant_status(state, headers, id, TenantStatus::Active)
}

/// The shared body of suspend/activate: ops key, tenant lookup (404
/// "tenant not found"), status write, 204. Idempotent by design — an
/// already-suspended tenant stays suspended, no error.
fn set_tenant_status(state: AppState, headers: HeaderMap, id: String, status: TenantStatus) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_platform_key(&headers) {
        return response;
    }
    let Some(tenant) = store.tenants.get_mut(&id) else {
        return error_response(StatusCode::NOT_FOUND, "tenant not found");
    };
    tenant.status = status;
    StatusCode::NO_CONTENT.into_response()
}

/// The error body, built in one place (Lessons 22/23/24's helper).
fn error_response(status: StatusCode, error: &str) -> Response {
    (status, Json(Error { error: error.to_string() })).into_response()
}

// ============================================================================
// Exercise machinery — inert until an exercise wakes it
// ============================================================================

/// The anti-pattern, as code: a user map keyed by username ALONE. It
/// collapses ("acme", "alice") and ("globex", "alice") into ONE entry —
/// and which alice it finds is decided by the map's ordering, not by the
/// request. Section 1's two alices are this bug, as data.
#[allow(dead_code)]
fn username_only_lookup<'a>(users: &'a BTreeMap<(String, String), User>, username: &str) -> Option<&'a User> {
    users
        .iter()
        .find(|((_, name), _)| *name == username)
        .map(|(_, user)| user)
}

// ============================================================================
// Helpers — the testing harness (Lessons 18-24's pattern) + auth plumbing
// ============================================================================

/// Fire ONE request at a router and read the response (tower::ServiceExt
/// oneshot — no TCP needed).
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

/// Fire a request AND print it as one line. Returns (status, parsed JSON
/// — Null if none) so the tour can pull values out of responses.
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
        "  {:<6} {:<26} -> {} {}",
        method.as_str(),
        uri,
        status,
        shown
    );
    (status, parsed)
}

fn json_body(value: Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

/// "Bearer {token}" — the Authorization header value, built in one place.
fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

/// Log a user in WITHIN a tenant and hand back the token — the tour's
/// sections all start from "authenticated as X in world Y", so the
/// login dance (with its X-Tenant-ID) lives here.
async fn login_token(app: Router, tenant: &str, username: &str) -> String {
    let (status, text) = hit(
        app,
        &Method::POST,
        "/login",
        &[("x-tenant-id", tenant)],
        json_body(json!({"username": username, "password": format!("{username}-password")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the seeded user {username} must be able to log in to {tenant}");
    let parsed: Value = serde_json::from_str(&text).expect("login response is JSON");
    parsed["token"]
        .as_str()
        .expect("login response carries a token")
        .to_string()
}

/// The role names out of a GET /roles body, in order.
fn role_names(body: &Value) -> Vec<&str> {
    body["roles"]
        .as_array()
        .expect("roles is an array")
        .iter()
        .filter_map(|role| role["name"].as_str())
        .collect()
}

/// argon2id hash -> PHC string (Lesson 22's exact pattern: random salt
/// every hash, deliberately slow params — $argon2id$v=19$m=19456,t=2,p=1).
fn hash_password(password: &str) -> String {
    let salt = argon2::password_hash::SaltString::generate(&mut OsRng);
    argon2::Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("argon2id only fails on broken params/salt")
        .to_string()
}

/// Verify a password against a PHC string. Same kdf Lesson 22 taught —
/// this lesson's subject starts AFTER this check passes, WITHIN a tenant.
fn verify_password(password: &str, phc: &str) -> bool {
    let Ok(parsed) = argon2::password_hash::PasswordHash::new(phc) else {
        return false;
    };
    argon2::Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Random hex from the OS CSPRNG (argon2's password-hash crate already
/// brings rand_core along — no extra dependency). 32 bytes -> 64 chars.
fn random_hex(byte_len: usize) -> String {
    let mut bytes = vec![0u8; byte_len];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}