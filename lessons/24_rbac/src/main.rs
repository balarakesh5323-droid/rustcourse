// ============================================================================
// Lesson 24 — RBAC: roles as data, permissions checked per request
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p rbac             # the guided tour
//     cargo run -p rbac -- --serve  # the real server
//
// NO containers needed — the store is in-memory (the AUTHORIZATION MODEL is
// the subject, storage is not), same call Lesson 23 made. Serve mode
// listens on http://127.0.0.1:3007.
//
// Concepts:
//   - authorization is DATA: permissions ("article:read"), roles (named
//     bundles of permissions), assignments (user -> roles) all live in
//     the store and are managed through an API — policy changes need no
//     code change and no redeploy
//   - login: argon2id verify (Lesson 22's kdf) -> opaque session token;
//     every protected request resolves token -> user, then checks the
//     permission the route demands
//   - 401 vs 403: "who are you?" vs "may you do this?" — two different
//     failures, two different codes, asserted separately
//   - wildcard permissions: "*", "article:*", "*:read" — the matcher's
//     exact semantics, pinned by assertions (section 5)
//   - dynamic means dangerous: the role-management endpoints ARE the most
//     privileged endpoints in the API — exercise 6 breaks that gate
//
// Lessons 18/21 carried toy auth (a header check, a bearer_user map with
// the honest comment "a REAL system verifies a signature here"); Lesson
// 22 built the real AUTHENTICATION (who are you?). This lesson is the
// other half: AUTHORIZATION (what may you do?) — with roles you can
// reshape at runtime. Lesson 23's articles API finally gets its door.
// ============================================================================

use argon2::password_hash::rand_core::{OsRng, RngCore};
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::{
    Json, Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, OnceLock};
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19/20/21/22/23)

// ============================================================================
// The domain types
// ============================================================================

/// An article — Lesson 23's domain type, now behind a door.
#[derive(Serialize, Clone)]
struct Article {
    id: i64,
    title: String,
    body: String,
    tags: Vec<String>,
}

/// What POST /articles accepts.
#[derive(Deserialize)]
struct NewArticle {
    title: String,
    body: String,
    tags: Vec<String>,
}

/// One documented error shape for every failure path — the shape Lessons
/// 22/23 established, reused here: `{"error": "..."}`.
#[derive(Serialize)]
struct Error {
    error: String,
}

/// POST /login body.
#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

/// POST /roles body: a new role is a NAME plus a bundle of permission
/// strings. Nothing about this shape is hardcoded anywhere else — the
/// API creates roles that never existed when the binary was compiled.
#[derive(Deserialize)]
struct NewRole {
    name: String,
    permissions: Vec<String>,
}

/// PUT /roles/{name}/permissions body: grant and revoke in one call.
#[derive(Deserialize)]
struct PermissionChange {
    add: Vec<String>,
    remove: Vec<String>,
}

/// POST /users/{name}/roles body.
#[derive(Deserialize)]
struct RoleAssignment {
    role: String,
}

/// A user: argon2id-hashed password (Lesson 22's kdf, same PHC strings).
/// The username is the store's map KEY — no field, no drift.
struct User {
    password_hash: String,
}

/// A role: a name and a bundle of permission strings. DATA — the whole
/// lesson hangs on this: no `enum Role`, no `match user.role`, nothing
/// compiled in. Roles are rows in the store, created and reshaped at
/// runtime through the API below.
#[derive(Clone)]
struct Role {
    name: String,
    permissions: BTreeSet<String>,
}

// ============================================================================
// The store — in-memory on purpose
// ============================================================================

/// The store: Lesson 18's `Arc<Mutex<T>>` in-memory pattern, same call as
/// Lesson 23 — the SUBJECT is the authorization model, and a lesson that
/// needs containers to demo RBAC points the wrong way. (A real system
/// puts these four maps in Postgres — Lesson 19's stack — and caches
/// lookups; the model below is identical either way.)
#[derive(Clone)]
struct AppState {
    store: Arc<Mutex<Store>>,
}

struct Store {
    users: BTreeMap<String, User>,
    /// session token -> username. The token is the SECRET; the map is the
    /// only thing that turns it into an identity (exercise 2 proves why
    /// deriving it from the username would be fatal).
    sessions: HashMap<String, String>,
    roles: BTreeMap<String, Role>,
    /// username -> role names. A user can hold SEVERAL roles — effective
    /// permissions are the UNION across them (dangling names ignored).
    user_roles: BTreeMap<String, BTreeSet<String>>,
    articles: Vec<Article>,
    next_id: i64,
}

impl AppState {
    fn seeded() -> Self {
        Self {
            store: Arc::new(Mutex::new(Store {
                users: seed_users(),
                sessions: HashMap::new(),
                roles: seed_roles(),
                user_roles: seed_assignments(),
                articles: vec![
                    Article {
                        id: 1,
                        title: "Lessons in Rust".to_string(),
                        body: "Two decades of Rust lessons, in one repo.".to_string(),
                        tags: vec!["rust".to_string(), "rbac".to_string()],
                    },
                    Article {
                        id: 2,
                        title: "Async axum".to_string(),
                        body: "Tokio, futures, and one handler at a time.".to_string(),
                        tags: vec!["async".to_string()],
                    },
                ],
                next_id: 3,
            })),
        }
    }
}

/// Three seeded users with argon2id-hashed passwords. The hashes are
/// computed ONCE per process (argon2id is deliberately slow — Lesson 22)
/// and reused by every seeded() call, so the tour's six sections stay
/// fast. The passwords are dev seeds ("alice-password" etc.) — the README
/// says so, and serve mode prints them.
fn seed_users() -> BTreeMap<String, User> {
    static HASHES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let hashes = HASHES.get_or_init(|| {
        ["alice", "bob", "carol"]
            .iter()
            .map(|name| ((*name).to_string(), hash_password(&format!("{name}-password"))))
            .collect()
    });
    hashes
        .iter()
        .map(|(name, hash)| (name.clone(), User { password_hash: hash.clone() }))
        .collect()
}

/// The seeded world: three roles, three users, one assignment each.
/// `admin` carries the bare `"*"` — a superuser spelled as DATA, which
/// is exactly the point: the binary never heard of it.
fn seed_roles() -> BTreeMap<String, Role> {
    let mut roles = BTreeMap::new();
    for (name, permissions) in [
        ("admin", vec!["*"]),
        ("editor", vec!["article:read", "article:write"]),
        ("viewer", vec!["article:read"]),
    ] {
        roles.insert(
            name.to_string(),
            Role {
                name: name.to_string(),
                permissions: permissions.into_iter().map(String::from).collect(),
            },
        );
    }
    roles
}

fn seed_assignments() -> BTreeMap<String, BTreeSet<String>> {
    let mut assignments = BTreeMap::new();
    assignments.insert("alice".to_string(), ["admin".to_string()].into_iter().collect());
    assignments.insert("bob".to_string(), ["editor".to_string()].into_iter().collect());
    assignments.insert("carol".to_string(), ["viewer".to_string()].into_iter().collect());
    assignments
}

// ============================================================================
// The authorization engine — three small functions, that's the whole thing
// ============================================================================

/// The matcher: does a GRANTED permission string cover a REQUIRED one?
///
/// Both sides are `resource:action` strings. Rules, in order:
///   - exact match wins (`"article:read"` covers `"article:read"`),
///   - `"*"` is just `"*:*"` spelled short — it covers everything,
///   - `"article:*"` covers any action on that resource,
///   - `"*:read"` covers any resource's read action.
///
/// This function is the entire "policy engine". Everything else — roles,
/// assignments, endpoints — is plumbing around it.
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
    // (exercise 5) the two wildcard arms below are what make roles
    // powerful AND dangerous. Replace them with `false` and run — the
    // tour halts in section 1, before any HTTP happens:
    //     let resource_matches = false;
    //     let action_matches = false;
    // -> panicked at ...: admin's * must grant everything
    // (alice's seeded "*" is the only grant that is not an exact match —
    //  and skip that assertion, and section 3's admin DELETE probe gets
    //  403 instead of 204: left: 403, right: 204)
    let resource_matches = granted_resource == "*" || granted_resource == required_resource;
    let action_matches = granted_action == "*" || granted_action == required_action;
    resource_matches && action_matches
}

/// Step 1 of every protected request: token -> username. Missing or
/// malformed header, or a token the sessions map has never seen -> 401.
/// Note the two different 401 messages: "authentication required" (no
/// credentials presented) vs "invalid or expired token" (credentials
/// presented, not recognized). Same code, different story — clients read
/// both.
fn authenticate(store: &Store, headers: &HeaderMap) -> Result<String, Response> {
    let Some(value) = headers.get(header::AUTHORIZATION).and_then(|value| value.to_str().ok()) else {
        // (exercise 3) swap UNAUTHORIZED for FORBIDDEN below and run — the
        // tour's no-token probe (section 2) gets 403 and panics:
        // -> assertion `left == right` failed
        //      left: 403
        //     right: 401
        // 401 means "who are you?"; 403 means "I know who you are, and
        // no". Collapsing them is a real-world bug: clients retry logins
        // on 401, not 403.
        return Err(error_response(StatusCode::UNAUTHORIZED, "authentication required"));
    };
    let Some(token) = value.strip_prefix("Bearer ") else {
        return Err(error_response(StatusCode::UNAUTHORIZED, "authentication required"));
    };
    match store.sessions.get(token) {
        Some(username) => Ok(username.clone()),
        None => Err(error_response(StatusCode::UNAUTHORIZED, "invalid or expired token")),
    }
}

/// Steps 1+2 in one call, used by every protected handler: authenticate
/// (401 paths), then check the permission the route demands (403 path).
/// The 403 body names the missing permission — operability: an on-call
/// engineer can fix the grant from the error alone.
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
    /// May this user perform the action? The union of the user's roles'
    /// permissions, run through the matcher. Role names that no longer
    /// exist (a role deleted out from under an assignment) contribute
    /// NOTHING — deletion propagates by construction.
    fn can(&self, username: &str, permission: &str) -> bool {
        self.granted(username).iter().any(|granted| grants(granted, permission))
    }

    /// The user's EFFECTIVE permissions: the union of every granted role's
    /// permission strings, sorted. Raw strings — wildcards included,
    /// verbatim. This is what GET /me/permissions shows: the honest list
    /// of what the matcher will see.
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

// ============================================================================
// main — the tour, or the real server
// ============================================================================

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    the_world_is_data();
    login_issues_tokens().await;
    the_guard_permits_and_denies().await;
    authorization_changes_at_runtime().await;
    the_matcher();
    the_live_api().await;
    capstone();

    println!("That's the whole loop: authenticate -> authorize -> reshape the policy");
    println!("AT RUNTIME, with the tour demanding every status. Run it for real:");
    println!("    cargo run -p rbac -- --serve   then  http://127.0.0.1:3007");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// SERVE MODE — `cargo run -p rbac -- --serve`. The same router as the
/// tour, on a real socket at http://127.0.0.1:3007. Ctrl-C to stop. No
/// containers, no setup.
async fn serve_for_real() {
    let state = AppState::seeded();
    let app = build_app(state);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3007").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3007: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (RBAC: roles as data) ==");
    println!();
    println!("  POST   /login                       public            (200 / 401)");
    println!("  GET    /me/permissions              any valid token   (200)");
    println!("  GET    /articles                    article:read      (200)");
    println!("  POST   /articles                    article:write     (201 / 401 / 403)");
    println!("  GET    /articles/{{id}}               article:read      (200 / 404)");
    println!("  DELETE /articles/{{id}}               article:delete    (204 / 401 / 403 / 404)");
    println!("  GET    /roles                       role:read         (200)");
    println!("  POST   /roles                       role:manage       (201 / 409)");
    println!("  DELETE /roles/{{name}}                role:manage       (204 / 404)");
    println!("  PUT    /roles/{{name}}/permissions    role:manage       (200 / 404)");
    println!("  POST   /users/{{name}}/roles          role:manage       (204 / 404)");
    println!();
    println!("  seeded logins (dev seeds — the README says so):");
    println!("    alice / alice-password    admin    permissions: *");
    println!("    bob   / bob-password      editor   permissions: article:read, article:write");
    println!("    carol / carol-password    viewer   permissions: article:read");
    println!();
    println!("  try it:  POST /login, then send  Authorization: Bearer <token>");
    println!("  on every other route. Reshape roles AS alice — the next");
    println!("  request from anyone obeys, no restart.");
    println!();

    axum::serve(listener, app).await.expect("serve until Ctrl-C");
}

// ============================================================================
// Section 1 — the world is data
// ============================================================================

/// The anti-pattern this lesson replaces, stated once: authorization
/// hardcoded as `match user.role { "admin" => allow, _ => 403 }`. One
/// role per user, no wildcards, and every policy change is a code change
/// plus a redeploy. Here, everything — permissions, roles, assignments —
/// is data in the store, printed below exactly as the API will see it.
fn the_world_is_data() {
    println!("== 1. The world: permissions, roles, assignments — ALL data ==");

    let state = AppState::seeded();
    let store = state.store.lock().expect("store lock");

    println!("  seeded users -> roles -> effective permissions (the store, not the code):");
    for username in ["alice", "bob", "carol"] {
        let roles = store
            .user_roles
            .get(username)
            .map(|set| set.iter().cloned().collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        println!(
            "    {:<6} roles: [{:<10}] permissions: {}",
            username,
            roles,
            store.granted(username).join(", ")
        );
    }
    println!();

    // The tour asserts its own story (the house rule since Lesson 19).
    assert!(store.can("alice", "role:manage"), "admin's * must grant everything");
    assert!(store.can("alice", "article:delete"), "admin's * must grant everything");

    assert!(store.can("bob", "article:write"), "editor writes articles");
    assert!(!store.can("bob", "article:delete"), "editor does NOT delete");
    assert!(store.can("carol", "article:read"), "viewer reads");
    assert!(!store.can("carol", "article:delete"), "viewer does not delete");
    assert!(!store.can("carol", "role:read"), "viewer cannot even see roles");
    assert_eq!(
        store.granted("carol"),
        vec!["article:read".to_string()],
        "effective permissions = the union across roles, raw strings"
    );
    println!("  (assertions passed: the seeded matrix — who can do what, and who canNOT)");
    println!();

    println!("  the anti-pattern, as code (bottom of this file):");
    println!("      match user.role {{ \"admin\" => allow, _ => 403 }}");
    println!(
        "  hardcoded_can(\"editor\", \"delete\") -> {} — and there is no way to say",
        hardcoded_can("editor", "delete")
    );
    println!("  'bob may delete THIS ONE THING' without shipping a new binary.");
    println!("  Data flips that in one API call — section 4 does it live.");
    println!();
}

// ============================================================================
// Section 2 — login: argon2id verify in, opaque session token out
// ============================================================================

/// Authentication is the SMALL half here: verify the password with
/// Lesson 22's argon2id, hand out an opaque 32-byte token from the OS
/// CSPRNG, map token -> username. (Lesson 22 built stateless JWTs; an
/// opaque session token is the other valid school — and this lesson's
/// subject is what happens AFTER: section 3 onward.) One error body for
/// wrong password AND unknown user — no user enumeration.
async fn login_issues_tokens() {
    println!("== 2. Login: argon2id verify in, opaque session token out ==");

    let app = build_app(AppState::seeded());

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "carol", "password": "wrong-password"})),
    )
    .await;
    // (exercise 1) skip the verify: in the login handler, replace
    // verify_password(...) with `true` and run — this probe gets 200:
    // -> assertion `left == right` failed
    //      left: 200
    //     right: 401
    // An auth check nobody exercises is an auth check nobody has.
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "ghost", "password": "whatever"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));
    println!("  wrong password AND unknown user -> the SAME 401 body (no enumeration)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "carol", "password": "carol-password"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = body["token"].as_str().expect("login response carries a token").to_string();
    // (exercise 2) make the token guessable: in the login handler, replace
    // `random_hex(32)` with `body.username.clone()` and run — a token
    // derived from identity ISN'T a credential:
    // -> panicked at ...: a session token must carry real entropy (32 bytes
    //    from OsRng) — never derived from the username
    //    (verified further: with the check dropped, the ghost-token probe
    //     in section 6 gets 200 — alice's name IS her session)
    assert!(
        token.len() >= 32,
        "a session token must carry real entropy (32 bytes from OsRng) — never derived from the username"
    );
    println!("  carol + correct password -> 200, token of {} hex chars (32 bytes, OsRng)", token.len());

    let carol_auth = bearer(&token);

    let (status, body) = show(app.clone(), Method::GET, "/articles", &[], Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED); // (exercise 3)
    assert_eq!(body, json!({"error": "authentication required"}));
    println!("  no Authorization header      -> 401 authentication required");

    let ghost_auth = bearer("alice");
    let (status, body) = show(app.clone(), Method::GET, "/articles", &[("authorization", &ghost_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid or expired token"}));
    println!("  \"Bearer alice\" (guessable)   -> 401 invalid or expired token");

    let (status, body) = show(app.clone(), Method::GET, "/articles", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 2);
    println!("  the real token               -> 200 (token -> user -> permission, in that order)");
    println!();
}

// ============================================================================
// Section 3 — the guard: authenticate -> 401, authorize -> 403
// ============================================================================

/// Every protected handler is the same two lines: require_permission (401
/// paths inside authenticate, then the 403 path), then the work. This
/// section walks one user per permission level so the matrix is visible:
/// carol reads but cannot write, bob writes but cannot delete, alice
/// (admin = "*") can do anything the matcher can express.
async fn the_guard_permits_and_denies() {
    println!("== 3. The guard: authenticate -> 401, authorize -> 403 ==");

    let app = build_app(AppState::seeded());
    let alice = login_token(app.clone(), "alice").await;
    let bob = login_token(app.clone(), "bob").await;
    let carol = login_token(app.clone(), "carol").await;
    let (alice_auth, bob_auth, carol_auth) = (bearer(&alice), bearer(&bob), bearer(&carol));

    let (status, body) = show(app.clone(), Method::GET, "/articles", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 2);
    println!("  carol (viewer)        GET  /articles   -> 200 (2 articles — has article:read)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &carol_auth)],
        json_body(json!({"title": "overreach", "body": "carol trying to write", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:write"}));
    println!("  carol (viewer)        POST /articles   -> 403 missing permission: article:write");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &bob_auth)],
        json_body(json!({"title": "editor's take", "body": "bob doing his job", "tags": []})),
    )
    .await;
    // (exercise 4) typo the permission: in create_article, change
    // "article:write" to "article:wite" and run — the 403 body NAMES the
    // typo, so carol's body assertion above panics FIRST:
    // -> assertion `left == right` failed
    //      left: Object {"error": String("missing permission: article:wite")}
    //     right: Object {"error": String("missing permission: article:write")}
    // (and bob's create below 403s instead of 201 — permission strings
    //  are DATA; the compiler cannot catch the typo. Real teams add
    //  constants + tests; README notes.)
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(3));
    println!("  bob (editor)          POST /articles   -> 201 id=3 (has article:write)");

    let (status, body) = show(app.clone(), Method::DELETE, "/articles/3", &[("authorization", &bob_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:delete"}));
    println!("  bob (editor)          DELETE /articles/3 -> 403 (editor does NOT delete)");

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/3", &[("authorization", &alice_auth)], Vec::new()).await;
    // (exercise 5) wildcards off in grants() (see the matcher) — the tour
    // halts EARLIER, in section 1 ("admin's * must grant everything");
    // skip that assertion and this probe gets 403 instead of 204:
    // -> assertion `left == right` failed
    //      left: 403
    //     right: 204
    assert_eq!(status, StatusCode::NO_CONTENT);
    println!("  alice (admin = \"*\")  DELETE /articles/3 -> 204 — the wildcard granted it");

    let (status, body) = show(app.clone(), Method::GET, "/me/permissions", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["permissions"], json!(["article:read"]));
    println!("  carol's GET /me/permissions -> [\"article:read\"] — the honest list");
    println!();
}

// ============================================================================
// Section 4 — the point of the lesson: policy changes at runtime
// ============================================================================

/// THE money section. Carol cannot delete — so an admin CREATES a role
/// that can, ASSIGNS it to carol, and the very same request that 403'd
/// now answers 204. No code change, no redeploy, no restart: the store
/// changed, and the next request obeyed. Then the revoke: delete the
/// role and carol is 403 AGAIN — deletion propagates to every user at
/// once. Finally, per-permission surgery: PUT grants ONE permission to
/// the editor role, and bob's next request obeys that too.
async fn authorization_changes_at_runtime() {
    println!("== 4. The point of the lesson: policy changes AT RUNTIME ==");

    let app = build_app(AppState::seeded());
    let alice = login_token(app.clone(), "alice").await;
    let bob = login_token(app.clone(), "bob").await;
    let carol = login_token(app.clone(), "carol").await;
    let (alice_auth, bob_auth, carol_auth) = (bearer(&alice), bearer(&bob), bearer(&carol));

    let (status, body) = show(app.clone(), Method::DELETE, "/articles/1", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:delete"}));
    println!("  carol (viewer)   DELETE /articles/1 -> 403 (before)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &carol_auth)],
        json_body(json!({"name": "escalate", "permissions": ["*"]})),
    )
    .await;
    // (exercise 6) downgrade the gate: in create_role, change
    // "role:manage" to "article:read" and run — carol's attempt below
    // SUCCEEDS and the assertion panics:
    // -> assertion `left == right` failed
    //      left: 201
    //     right: 403
    // Privilege escalation in ONE edit — the role-management endpoints
    // are the most privileged in the API. Gate them hardest, audit them.
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: role:manage"}));
    println!("  carol            POST /roles {{escalate:*}} -> 403 (the gate that matters most)");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"name": "moderator", "permissions": ["article:*"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["permissions"], json!(["article:*"]));
    println!("  alice (admin)    POST /roles {{moderator:[article:*]}} -> 201 — a role that");
    println!("                     did not exist when the binary was compiled");

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"name": "moderator", "permissions": ["article:*"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"error": "role already exists"}));
    println!("  alice            POST /roles (again)     -> 409 role already exists");

    let (status, _) = show(
        app.clone(),
        Method::POST,
        "/users/carol/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"role": "moderator"})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    println!("  alice            POST /users/carol/roles -> 204 (assignment is data too)");

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/1", &[("authorization", &carol_auth)], Vec::new()).await;
    // THE FLIP: the exact request that 403'd three steps ago. Nothing was
    // redeployed; the store changed and this request obeyed.
    assert_eq!(status, StatusCode::NO_CONTENT);
    println!("  carol            DELETE /articles/1      -> 204 — THE FLIP (same request!)");

    let (status, body) = show(app.clone(), Method::GET, "/me/permissions", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    // sorted, and "*" (ASCII 42) sorts BEFORE letters — lexicographic, not semantic
    assert_eq!(body["permissions"], json!(["article:*", "article:read"]));
    println!("  carol's /me/permissions now -> [\"article:*\", \"article:read\"] (the union, verbatim)");

    let (status, _) = hit(app.clone(), &Method::DELETE, "/roles/moderator", &[("authorization", &alice_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/2", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    println!("  alice deletes the role -> carol's DELETE /articles/2 is 403 AGAIN —");
    println!("  revocation propagates to every user AT ONCE (dangling assignments ignored)");

    let (status, body) = show(
        app.clone(),
        Method::PUT,
        "/roles/editor/permissions",
        &[("authorization", &alice_auth)],
        json_body(json!({"add": ["article:delete"], "remove": []})),
    )
    .await;
    // (exercise 7) drop the grant: in update_role_permissions, comment out
    // the `for permission in &body.add` loop and run — the PUT below
    // answers 200 but the permissions are unchanged:
    // -> assertion `left == right` failed: the grant must land in the role's permission set
    //      left: Array [String("article:read"), String("article:write")]
    //     right: Array [String("article:delete"), String("article:read"), String("article:write")]
    // Dynamic policy means the API MUTATES authorization — every write
    // here deserves an audit log (README: capstone ideas).
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["permissions"],
        json!(["article:delete", "article:read", "article:write"]),
        "the grant must land in the role's permission set"
    );
    println!("  alice            PUT /roles/editor/permissions -> 200 (one permission, surgically)");

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/2", &[("authorization", &bob_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    println!("  bob              DELETE /articles/2       -> 204 — his very next request obeyed");
    println!();
}

// ============================================================================
// Section 5 — the matcher: wildcard semantics, pinned
// ============================================================================

/// The policy engine is one function, and its semantics are pinned here —
/// a table of (granted, required) -> bool, asserted row by row. Wildcards
/// are a real-world footgun ("article:*" is a superuser for articles),
/// so the rules get stated exactly: resources must match (or one is *),
/// AND actions must match (or one is *). Exact strings still match
/// exactly — the wildcards are arms OR'd in, not a rewrite.
fn the_matcher() {
    println!("== 5. The matcher: wildcard semantics, pinned ==");

    let cases = [
        ("*", "article:delete", true),
        ("article:*", "article:delete", true),
        ("article:*", "role:manage", false),
        ("*:read", "article:read", true),
        ("*:read", "article:write", false),
        ("article:read", "article:write", false),
        ("article:read", "article:read", true),
        ("admin", "admin", true),
    ];
    for (granted, required, expected) in cases {
        let actual = grants(granted, required);
        assert_eq!(actual, expected, "grants({granted:?}, {required:?})");
        println!("  grants({granted:<14} {required:<16}) -> {actual:<5}");
    }
    println!();
    println!("  the rule: both sides are resource:action; resources must be equal (or one");
    println!("  is *) AND actions must be equal (or one is *). \"*\" is \"*:*\" spelled short.");
    println!("  Eight rows, one function — this is the whole policy engine. Everything");
    println!("  else (roles, assignments, endpoints) is plumbing around it.");
    println!();
}

// ============================================================================
// Section 6 — the live API: every route, every status, one session
// ============================================================================

/// The contract sweep (the house rule since Lesson 19: the tour asserts
/// its own story). One fresh app, one continuous session — the exact
/// sequence the README's curl walkthrough and the smoke test run against
/// serve mode. Every route gets visited; every status the API can return
/// gets demanded: 200, 201, 204, 401 (x2 kinds), 403, 404, 409 — with the
/// exact documented Error bodies.
async fn the_live_api() {
    println!("== 6. The live API: every route, every status, one session ==");

    let app = build_app(AppState::seeded());

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/login",
        &[],
        json_body(json!({"username": "carol", "password": "WRONG"})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid username or password"}));

    let alice = login_token(app.clone(), "alice").await;
    let bob = login_token(app.clone(), "bob").await;
    let carol = login_token(app.clone(), "carol").await;
    let (alice_auth, bob_auth, carol_auth) = (bearer(&alice), bearer(&bob), bearer(&carol));
    println!("  logged in: alice (admin/*), bob (editor), carol (viewer)");

    let no_auth: &[(&str, &str)] = &[];
    let (status, body) = show(app.clone(), Method::GET, "/articles", no_auth, Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "authentication required"}));

    let ghost_auth = bearer("alice");
    let (status, body) = show(app.clone(), Method::GET, "/articles", &[("authorization", &ghost_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({"error": "invalid or expired token"}));

    let (status, body) = show(app.clone(), Method::GET, "/articles", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().map_or(0, Vec::len), 2);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &carol_auth)],
        json_body(json!({"title": "overreach", "body": "x", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:write"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/articles",
        &[("authorization", &bob_auth)],
        json_body(json!({"title": "editor's take", "body": "y", "tags": []})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["id"], json!(3));

    let (status, body) = show(app.clone(), Method::DELETE, "/articles/3", &[("authorization", &bob_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: article:delete"}));

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/3", &[("authorization", &alice_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = show(app.clone(), Method::GET, "/articles/999", &[("authorization", &alice_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "article not found"}));

    let (status, body) = show(app.clone(), Method::GET, "/roles", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: role:read"}));

    let (status, body) = show(app.clone(), Method::GET, "/roles", &[("authorization", &alice_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = body["roles"]
        .as_array()
        .expect("roles is an array")
        .iter()
        .filter_map(|role| role["name"].as_str())
        .collect();
    assert_eq!(names, vec!["admin", "editor", "viewer"]);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &carol_auth)],
        json_body(json!({"name": "escalate", "permissions": ["*"]})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, json!({"error": "missing permission: role:manage"}));

    let (status, _) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"name": "moderator", "permissions": ["article:*"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"name": "moderator", "permissions": ["article:*"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body, json!({"error": "role already exists"}));

    let (status, _) = show(
        app.clone(),
        Method::POST,
        "/users/carol/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"role": "moderator"})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/users/ghost/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"role": "admin"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "user not found"}));

    let (status, body) = show(
        app.clone(),
        Method::POST,
        "/users/alice/roles",
        &[("authorization", &alice_auth)],
        json_body(json!({"role": "nonexistent"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"error": "role not found"}));

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/1", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT); // the flip, again

    let (status, _) = hit(app.clone(), &Method::DELETE, "/roles/moderator", &[("authorization", &alice_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/2", &[("authorization", &carol_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::FORBIDDEN); // revoked, again

    let (status, body) = show(
        app.clone(),
        Method::PUT,
        "/roles/editor/permissions",
        &[("authorization", &alice_auth)],
        json_body(json!({"add": ["article:delete"], "remove": []})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["permissions"],
        json!(["article:delete", "article:read", "article:write"])
    );

    let (status, _) = hit(app.clone(), &Method::DELETE, "/articles/2", &[("authorization", &bob_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = show(app.clone(), Method::GET, "/me/permissions", &[("authorization", &bob_auth)], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"username": "bob", "permissions": ["article:delete", "article:read", "article:write"]})
    );

    println!();
    println!("  every route visited; every status demanded: 200, 201, 204, 401 (x2 kinds),");
    println!("  403, 404, 409 — each with its exact documented Error body.");
    println!();
}

// ============================================================================
// Section 7 — capstone: the whole door
// ============================================================================

/// No requests here — sections 2-6 already ran them. This is the map:
/// one public door (login), one self-service mirror (/me/permissions),
/// and two resource families (articles, roles) where every route names
/// the permission it demands.
fn capstone() {
    println!("== 7. Capstone: the whole door ==");
    println!("  POST   /login                       public            -> 200 {{token, username}} / 401");
    println!("  GET    /me/permissions              any valid token   -> 200 {{username, permissions}}");
    println!("  GET    /articles                    article:read      -> 200 [Article]");
    println!("  POST   /articles                    article:write     -> 201 Article / 403");
    println!("  GET    /articles/{{id}}               article:read      -> 200 / 404");
    println!("  DELETE /articles/{{id}}               article:delete    -> 204 / 404");
    println!("  GET    /roles                       role:read         -> 200 {{roles}}");
    println!("  POST   /roles                       role:manage       -> 201 / 409");
    println!("  DELETE /roles/{{name}}                role:manage       -> 204 / 404");
    println!("  PUT    /roles/{{name}}/permissions    role:manage       -> 200 / 404");
    println!("  POST   /users/{{name}}/roles          role:manage       -> 204 / 404");
    println!();
    println!("  every failure carries the Lessons 22/23 Error shape: {{\"error\": \"...\"}}");
    println!("  401 = no/unknown credentials; 403 = known credentials, missing permission.");
    println!();
    println!("  Authorization is DATA now: create a role, assign it, and the next request");
    println!("  obeys — no code change, no redeploy. And the danger comes with it: the");
    println!("  role-management endpoints are the most privileged in the API (exercise 6");
    println!("  downgrades that gate in one edit), permission strings are unchecked by the");
    println!("  compiler (exercise 4), and wildcards concentrate power (section 5).");
    println!("  Real systems answer with audit logs on every policy write — the capstone");
    println!("  ideas in the README are where to take it from here.");
    println!();
    println!("  the same router, on a real socket: cargo run -p rbac -- --serve");
    println!();
}

// ============================================================================
// The API — router and handlers
// ============================================================================

/// Build the router — one place, both modes (tour oneshots + serve).
/// Every protected handler starts the same way: require_permission, then
/// the work. The permission string IS the route's policy — change it and
/// the behavior changes with it (exercise 4).
fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/me/permissions", get(me_permissions))
        .route("/articles", get(list_articles).post(create_article))
        .route("/articles/{id}", get(get_article).delete(delete_article))
        .route("/roles", get(list_roles).post(create_role))
        .route("/roles/{name}", delete(delete_role))
        .route("/roles/{name}/permissions", put(update_role_permissions))
        .route("/users/{name}/roles", post(assign_role))
        .with_state(state)
}

/// POST /login — verify the password (argon2id, Lesson 22's kdf), issue
/// an opaque session token. ONE error body for wrong password and unknown
/// user: telling them apart would let anyone enumerate accounts.
async fn login(State(state): State<AppState>, Json(body): Json<Credentials>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    let user = store.users.get(&body.username);
    let credentials_ok = user.is_some_and(|user| verify_password(&body.password, &user.password_hash));
    // (exercise 1) the call above is the auth check: replace
    // verify_password(&body.password, &user.password_hash) with `true`
    // and run — section 2's wrong-password probe gets 200 instead of 401.
    if !credentials_ok {
        return error_response(StatusCode::UNAUTHORIZED, "invalid username or password");
    }
    // (exercise 2) the token below must stay unguessable: replace
    // `random_hex(32)` with `body.username.clone()` and run — "Bearer
    // alice" becomes a working credential and section 2's guessable-token
    // probe panics. Tokens carry ENTROPY, not identity.
    let token = random_hex(32);
    store.sessions.insert(token.clone(), body.username.clone());
    (
        StatusCode::OK,
        Json(json!({"token": token, "username": body.username})),
    )
        .into_response()
}

/// GET /me/permissions — any VALID token, no permission needed: seeing
/// your own effective permissions is self-service, and it's the first
/// place to look when "why can't I do X?" comes up. Raw strings, sorted,
/// wildcards verbatim — the honest list the matcher sees.
async fn me_permissions(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    let username = match authenticate(&store, &headers) {
        Ok(username) => username,
        Err(response) => return response,
    };
    let permissions = store.granted(&username);
    Json(json!({"username": username, "permissions": permissions})).into_response()
}

/// GET /articles — demands article:read.
async fn list_articles(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "article:read") {
        return response;
    }
    Json(store.articles.clone()).into_response()
}

/// GET /articles/{id} — demands article:read; 404 when the article is
/// gone (the Lessons 22/23 Error shape).
async fn get_article(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    let store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "article:read") {
        return response;
    }
    match store.articles.iter().find(|article| article.id == id) {
        Some(article) => Json(article.clone()).into_response(),
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// POST /articles — demands article:write; 201 + Location on success.
async fn create_article(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<NewArticle>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    // (exercise 4) the permission string below is DATA — the compiler
    // cannot check it. Type "article:wite" and run: the typo lands in
    // the 403 body, and section 3's first body assertion (carol's
    // overreach probe) panics on it. Constants + tests are the
    // real-world answer (README); the tour is this lesson's answer.
    if let Err(response) = require_permission(&store, &headers, "article:write") {
        return response;
    }
    let id = store.next_id;
    store.next_id += 1;
    let article = Article {
        id,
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

/// DELETE /articles/{id} — demands article:delete; 204, or 404 when
/// already gone.
async fn delete_article(State(state): State<AppState>, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "article:delete") {
        return response;
    }
    match store.articles.iter().position(|article| article.id == id) {
        Some(position) => {
            store.articles.remove(position);
            StatusCode::NO_CONTENT.into_response()
        }
        None => error_response(StatusCode::NOT_FOUND, "article not found"),
    }
}

/// GET /roles — demands role:read. Sorted by name, permissions verbatim.
async fn list_roles(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "role:read") {
        return response;
    }
    let roles: Vec<Value> = store
        .roles
        .values()
        .map(|role| json!({"name": role.name, "permissions": role.permissions}))
        .collect();
    Json(json!({"roles": roles})).into_response()
}

/// POST /roles — demands role:manage. This endpoint IS the most
/// privileged one in the API: whoever calls it can grant themselves
/// anything. 201 on success, 409 when the name is taken.
/// (exercise 6 lives here — see the permission string.)
async fn create_role(State(state): State<AppState>, headers: HeaderMap, Json(body): Json<NewRole>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    // (exercise 6) downgrade the gate: change "role:manage" to
    // "article:read" and run — section 4's carol probe SUCCEEDS (201)
    // and panics. Privilege escalation in one edit.
    if let Err(response) = require_permission(&store, &headers, "role:manage") {
        return response;
    }
    if store.roles.contains_key(&body.name) {
        return error_response(StatusCode::CONFLICT, "role already exists");
    }
    let permissions: BTreeSet<String> = body.permissions.into_iter().collect();
    store.roles.insert(body.name.clone(), Role {
        name: body.name.clone(),
        permissions: permissions.clone(),
    });
    (StatusCode::CREATED, Json(json!({"name": body.name, "permissions": permissions}))).into_response()
}

/// DELETE /roles/{name} — demands role:manage; 204, or 404 when unknown.
/// Deletion PROPAGATES: the role name is removed from every user's
/// assignment list in the same call, and even if a dangling name lingered,
/// Store::can ignores role names that don't exist — revocation is total.
async fn delete_role(State(state): State<AppState>, headers: HeaderMap, Path(name): Path<String>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "role:manage") {
        return response;
    }
    if store.roles.remove(&name).is_none() {
        return error_response(StatusCode::NOT_FOUND, "role not found");
    }
    for assigned in store.user_roles.values_mut() {
        assigned.remove(&name);
    }
    StatusCode::NO_CONTENT.into_response()
}

/// PUT /roles/{name}/permissions — demands role:manage; grant AND revoke
/// individual permissions in one call. This is per-permission surgery:
/// no need to create a new role for one new ability.
async fn update_role_permissions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(body): Json<PermissionChange>,
) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "role:manage") {
        return response;
    }
    let Some(role) = store.roles.get_mut(&name) else {
        return error_response(StatusCode::NOT_FOUND, "role not found");
    };
    // (exercise 7) comment out the add loop below and run — section 4's
    // PUT answers 200 but the grant never lands, and bob's delete stays
    // 403. The assertion on the returned permissions panics first.
    for permission in &body.add {
        role.permissions.insert(permission.clone());
    }
    for permission in &body.remove {
        role.permissions.remove(permission);
    }
    Json(json!({"name": role.name, "permissions": role.permissions})).into_response()
}

/// POST /users/{name}/roles — demands role:manage; 204 (idempotent:
/// assigning a role a user already holds is a no-op, not an error), or
/// 404 when the user or the role doesn't exist.
async fn assign_role(State(state): State<AppState>, headers: HeaderMap, Path(username): Path<String>, Json(body): Json<RoleAssignment>) -> Response {
    let mut store = state.store.lock().expect("store lock");
    if let Err(response) = require_permission(&store, &headers, "role:manage") {
        return response;
    }
    if !store.users.contains_key(&username) {
        return error_response(StatusCode::NOT_FOUND, "user not found");
    }
    if !store.roles.contains_key(&body.role) {
        return error_response(StatusCode::NOT_FOUND, "role not found");
    }
    store.user_roles.entry(username).or_default().insert(body.role);
    StatusCode::NO_CONTENT.into_response()
}

/// The error body, built in one place (Lessons 22/23's helper).
fn error_response(status: StatusCode, error: &str) -> Response {
    (status, Json(Error { error: error.to_string() })).into_response()
}

// ============================================================================
// Exercise machinery — inert until an exercise wakes it
// ============================================================================

/// The anti-pattern, as code: authorization as a hardcoded match on a
/// role NAME. Section 1 prints what it can't express — and every change
/// to it is a code change plus a redeploy, which is the entire reason
/// roles-as-data exists.
#[allow(dead_code)]
fn hardcoded_can(role: &str, _action: &str) -> bool {
    role == "admin"
}

// ============================================================================
// Helpers — the testing harness (Lessons 18-23's pattern) + auth plumbing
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

/// Log a seeded user in and hand back the token — the tour's sections
/// all start from "authenticated as X", so the login dance lives here.
async fn login_token(app: Router, username: &str) -> String {
    let (status, text) = hit(
        app,
        &Method::POST,
        "/login",
        &[],
        json_body(json!({"username": username, "password": format!("{username}-password")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the seeded user {username} must be able to log in");
    let parsed: Value = serde_json::from_str(&text).expect("login response is JSON");
    parsed["token"]
        .as_str()
        .expect("login response carries a token")
        .to_string()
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
/// this lesson's subject starts AFTER this check passes.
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