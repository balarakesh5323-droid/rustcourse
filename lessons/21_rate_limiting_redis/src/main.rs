// ============================================================================
// Lesson 21 — Rate limiting with Redis: IP, User-Agent, user
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p rate_limiting_redis             # the guided tour
//     cargo run -p rate_limiting_redis -- --serve  # the real server
//
// BOTH MODES NEED A RUNNING REDIS. Quickest way (Docker):
//
//     docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine
//
// (6399 on the host because 6379 is taken on this machine — point
// REDIS_URL at whatever port you choose.) The lesson reads REDIS_URL
// when you set it; without it, it uses redis://127.0.0.1:6399. Nothing
// listening → the lesson prints the setup commands and exits (no stack
// trace).
//
// A server that answers everyone gets hammered — by crawlers, by
// brute-force logins, by one client in a retry loop, by you at 3am
// debugging. Rate limiting is the bouncer: count what each visitor
// has done recently, and say "not now" (HTTP 429) when they've had
// enough. The counting has to be FAST (every request pays for it) and
// SHARED (every server instance sees the same budget) — which is
// exactly what Redis is for: in-memory, sub-millisecond, one place
// all instances talk to.
//
//   1. connect — Client::open + ConnectionManager (multiplexed, self-healing)
//   2. fixed window — INCR + EXPIRE: two commands, one famous flaw
//   3. sliding window — a ZSET log in one Lua script (atomic by construction)
//   4. dimensions — key on IP, User-Agent, user; what each is worth
//   5. capstone — middleware + route_layer, three budgets, 429 contract,
//      self-tested with tower oneshot (Lesson 19's harness, again)
//
// Callbacks:
//   - middleware layers, route composition        (Lessons 16/18)
//   - State<T>, extractors                        (Lessons 16/18/19/20)
//   - serde shapes: Json in, Json out             (Lesson 17)
//   - oneshot-driven self-test, --serve           (Lessons 16/18/19/20)
//   - env config + graceful exit                  (Lessons 19/20)
//   - slate reset (FLUSHDB = TRUNCATE = bucket wipe)  (Lessons 19/20)
//   - Result + `?`, match on error enums          (Lessons 7/8)
//
// TWO MODES:
//
//   default      The guided tour: five sections against a real Redis.
//                The tour FLUSHDBs at the start, so runs are
//                deterministic.
//   -- --serve   Skip the tour and serve the capstone API for real on
//                http://127.0.0.1:3004 until Ctrl-C.
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::time::Duration;

use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State, connect_info::ConnectInfo},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use redis::aio::ConnectionManager;
use redis::{Client, RedisError, Script};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::{
    OnceLock,
    atomic::{AtomicU64, Ordering},
};
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19/20)

/// Every rate-limit key lives under this prefix (namespacing, Lesson 20's
/// `uploads/` idea): `rl21:ip:203.0.113.7`, `rl21:ua:...`, `rl21:user:alice`.
const KEY_PREFIX: &str = "rl21";

/// The sliding-window limiter, as one Lua script. Runs ENTIRELY inside
/// Redis, in one atomic step — no other command can interleave, so two
/// simultaneous requests can't both read "limit - 1" and both walk in.
///
///   KEYS[1]  the sorted set holding this visitor's request log
///   ARGV[1]  now (epoch ms)          ARGV[2]  window (ms)
///   ARGV[3]  limit                   ARGV[4]  unique member for this request
///
/// Returns {allowed, count_after, retry_after_ms}:
///   {1, n, 0}      allowed; n requests are now in the log
///   {0, n, retry}  denied; n in the log; retry = ms until the oldest
///                  entry slides out of the window (the earliest the
///                  visitor may try again)
const SLIDING_WINDOW_LUA: &str = r#"
redis.call('ZREMRANGEBYSCORE', KEYS[1], '-inf', ARGV[1] - ARGV[2])
local count = redis.call('ZCARD', KEYS[1])
if count < tonumber(ARGV[3]) then
    redis.call('ZADD', KEYS[1], ARGV[1], ARGV[4])
    redis.call('PEXPIRE', KEYS[1], ARGV[2])
    return {1, count + 1, 0}
else
    local oldest = redis.call('ZRANGE', KEYS[1], 0, 0, 'WITHSCORES')
    local retry = tonumber(oldest[2]) + tonumber(ARGV[2]) - tonumber(ARGV[1])
    return {0, count, retry}
end
"#;

/// The compiled script, built once on first use and shared forever.
/// Script::new hashes the code (SHA1, for EVALSHA) and clones the
/// source — cheap, but not free, and not const (it owns Strings), so
/// OnceLock is the zero-dependency lazy static. (invoke_async re-loads
/// it automatically after a NOSCRIPT — e.g. after a Redis restart.)
static SLIDING_WINDOW: OnceLock<Script> = OnceLock::new();

fn sliding_window() -> &'static Script {
    SLIDING_WINDOW.get_or_init(|| Script::new(SLIDING_WINDOW_LUA))
}

/// Unique-ish IDs for ZSET members (members must be unique or ZADD
/// would just re-score an existing entry instead of counting a new one).
static REQUEST_ID: AtomicU64 = AtomicU64::new(0);

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    let redis_url = redis_url();
    ensure_redis_is_up(&redis_url);

    let conn = connect(&redis_url).await;

    // The tour's slate reset (section 1): FLUSHDB is this lesson's
    // TRUNCATE (Lesson 19) / bucket wipe (Lesson 20), so every run
    // starts from the same empty counters.
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut conn.clone())
        .await
        .expect("flush");

    connect_and_ping(&conn).await;
    fixed_window_counter(&mut conn.clone()).await;
    sliding_window_log(&mut conn.clone()).await;
    dimensions(&mut conn.clone()).await;
    capstone(&conn).await;

    println!("That's rate limiting: count fast, share the count, say 429 politely.");
    println!("    cargo run -p rate_limiting_redis -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// CONNECT — the redis crate's two-level shape: a Client (config +
/// connection factory, Clone) and a ConnectionManager (a live,
/// multiplexed connection that reconnects itself). The manager is the
/// thing you share: it's Clone (an Arc inside), so every request task
/// gets a handle for free — the same "cheap Clone = axum State" story
/// as Lesson 19's PgPool and Lesson 20's S3 Client.
async fn connect_and_ping(conn: &ConnectionManager) {
    println!("== 1. Connect: Client::open + ConnectionManager ==");
    println!("  REDIS_URL = {}", redis_url());
    println!(
        "  PING -> {:?}",
        redis::cmd("PING")
            .query_async::<String>(&mut conn.clone())
            .await
            .expect("ping")
    );

    println!();
    println!("ConnectionManager: one TCP connection, many requests interleaved on it");
    println!("(multiplexed), with automatic reconnect if Redis blips. Clone it per");
    println!("request — it's an Arc, not a copy. No pool tuning, no pool exhaustion:");
    println!("the multiplexed connection IS the pool.");

    println!();
}

/// FIXED WINDOW — the simplest limiter there is: a counter per window.
///
///   INCR rl21:demo:fixed        (creates the key at 1 if missing)
///   EXPIRE key 60 NX            (first hit only: the counter dies with the window)
///   count <= limit ? allow : 429
///
/// Two commands, no locks, works everywhere. And one famous flaw: the
/// window is a hard edge, so a client can spend a full window's budget
/// at the END of one window and a full window's budget at the START of
/// the next — 2x the limit in (almost) two windows' time:
///
///   window 1: |..........XXXX|   window 2: |XXXX..........|
///                    ^ limit spent here        ^ limit again
///                     (4 requests at t=0.9s)     (4 more at t=1.1s)
///
/// Section 3 builds the fix.
async fn fixed_window_counter(conn: &mut ConnectionManager) {
    println!("== 2. Fixed window: INCR + EXPIRE, and its boundary burst ==");

    let key = format!("{KEY_PREFIX}:demo:fixed");
    let (limit, window) = (4u32, Duration::from_secs(60));

    for _ in 0..5 {
        let count: i64 = redis::cmd("INCR")
            .arg(&key)
            .query_async(conn)
            .await
            .expect("incr");
        if count == 1 {
            // NX: only set the TTL if the key has none — so retries of
            // the FIRST request don't reset the window. (GOTCHA: if the
            // process dies between INCR and EXPIRE, the key lives
            // forever. Production fix: do both in one Lua script, or
            // accept it — a stuck bucket heals when the key is deleted.)
            let _: bool = redis::cmd("EXPIRE")
                .arg(&key)
                .arg(window.as_secs())
                .arg("NX")
                .query_async(conn)
                .await
                .expect("expire");
        }
        let verdict = if count <= limit as i64 {
            "allowed"
        } else {
            "429"
        };
        println!("  request {count}: {verdict}");
    }
    let ttl: i64 = redis::cmd("TTL")
        .arg(&key)
        .query_async(conn)
        .await
        .expect("ttl");
    println!("  TTL on the counter: {ttl}s (the window closes and the key vanishes)");

    println!();
    println!("The flaw is the hard edge: budget spent at the END of window N plus");
    println!("budget at the START of window N+1 = up to 2x limit in ~one window.");
    println!("Harmless for coarse limits, a gift to abusers on tight ones.");

    // Exercise 2: keys are typed by whatever wrote them first. SET put
    // a STRING here; INCR demands an integer. Uncomment and run (then
    // comment it back):
    //
    // let _: () = redis::cmd("SET").arg(format!("{KEY_PREFIX}:probe:str")).arg("hello").query_async(conn).await.unwrap();
    // redis::cmd("INCR").arg(format!("{KEY_PREFIX}:probe:str")).query_async::<i64>(conn).await.unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    ResponseError: value is not an integer or out of range
    //    (Redis's own INCR message — the key holds "hello", not a number)

    // Exercise 4: the reply type is yours to choose — and to get wrong.
    // INCR answers an INTEGER; asking for a Vec<i64> (an ARRAY type)
    // fails the conversion. Uncomment and run (then comment it back):
    //
    // let _: Vec<i64> = redis::cmd("INCR").arg(format!("{KEY_PREFIX}:probe:count")).query_async(conn).await.unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    Incompatible type - "Response type not vector compatible." (value was int(1))

    println!();
}

/// SLIDING WINDOW — instead of one counter per window, keep a LOG: a
/// sorted set whose members are the request timestamps, scored by when
/// they happened. Before every check: drop entries older than the
/// window, count what's left, admit if under the limit. The window
/// slides with the clock — no hard edge, no boundary burst.
///
/// The whole check is ONE Lua script (SLIDING_WINDOW_LUA at the top of
/// the file) because the three steps — prune, count, add — must not be
/// separable: two requests interleaving between "count" and "add" is
/// exactly the over-admission race. Redis runs scripts atomically:
/// nothing else executes mid-script. (Yes, even across clients.)
async fn sliding_window_log(conn: &mut ConnectionManager) {
    println!("== 3. Sliding window: a ZSET log in one Lua script ==");

    let key = format!("{KEY_PREFIX}:demo:slide");
    let rule = Rule {
        limit: 3,
        window: Duration::from_secs(1),
    };

    for i in 1..=4 {
        let verdict = sliding_window_check(conn, &key, &rule)
            .await
            .expect("sliding window check");
        println!(
            "  request {i}: {} (log holds {}, retry in {} ms)",
            if verdict.allowed { "allowed" } else { "429" },
            verdict.count,
            verdict.retry_after_ms
        );
    }

    println!("  ...waiting for the window to slide...");
    tokio::time::sleep(Duration::from_millis(1200)).await;
    let verdict = sliding_window_check(conn, &key, &rule)
        .await
        .expect("after the slide");
    println!(
        "  after 1.2s: {} (the oldest entries fell out; log holds {})",
        if verdict.allowed { "allowed" } else { "429" },
        verdict.count
    );

    println!();
    println!("The log IS the window: every check looks at the last `window` ms from");
    println!("NOW, not at a fixed bucket. Cost: one ZSET entry per request (bounded");
    println!("by the limit) instead of one counter — Redis laughs at that.");

    // Exercise 1: the script builder is just methods — same story as
    // Lesson 20's fluent S3 builders — so a misspelling dies at compile
    // time. Uncomment and build (then comment it back):
    //
    // let _: Vec<i64> = sliding_window().key(&key).argumnet(0).invoke_async(conn).await.unwrap();
    // -> error[E0599]: no method named `argumnet` found for struct
    //    `ScriptInvocation<'a>` in the current scope

    println!();
}

/// DIMENSIONS — a limiter is only as good as the thing it keys on.
/// "One visitor" has to be NAMED before you can count them, and every
/// naming scheme has a spoofing story:
///
///   ip            cheap, universal, shared by everyone behind one NAT
///                 or carrier; X-Forwarded-For is a HEADER — only
///                 trustworthy from a proxy you control (exercise 6)
///   user-agent    trivially forgeable; useful for shaping (one rogue
///                 script hogs its own budget), never for identity
///   user          the real deal — but it only exists AFTER auth, so
///                 the limiter must run behind authentication (Lesson
///                 22's job), or "per user" means "per claim"
///
/// The lesson's answer: all three, each with its own budget and its own
/// key namespace, checked together — a visitor has to stay inside EVERY
/// line, and the tightest one bites first.
async fn dimensions(conn: &mut ConnectionManager) {
    println!("== 4. Dimensions: IP, User-Agent, user — separate budgets ==");

    // Two "visitors" sharing one IP (a NAT gateway, an office, a
    // family): separate User-Agent budgets, so one heavy tab doesn't
    // brick the other:
    let rule = Rule {
        limit: 2,
        window: Duration::from_secs(60),
    };

    let firefox_key = format!("{KEY_PREFIX}:ua:firefox/135");
    let chrome_key = format!("{KEY_PREFIX}:ua:chrome/135");
    for ua in ["firefox/135", "chrome/135"] {
        let first = sliding_window_check(conn, &format!("{KEY_PREFIX}:ua:{ua}"), &rule)
            .await
            .expect("ua budget");
        println!(
            "  {ua}: request 1 -> {} (budget 2, key rl21:ua:<agent>)",
            if first.allowed { "allowed" } else { "429" }
        );
    }
    let second = sliding_window_check(conn, &firefox_key, &rule)
        .await
        .expect("firefox budget");
    println!(
        "  firefox/135: request 2 -> {} (budget now spent)",
        if second.allowed { "allowed" } else { "429" }
    );
    let third = sliding_window_check(conn, &firefox_key, &rule)
        .await
        .expect("firefox budget");
    println!(
        "  firefox/135: request 3 -> {} (firefox is out)",
        if third.allowed { "allowed" } else { "429" }
    );
    let chrome = sliding_window_check(conn, &chrome_key, &rule)
        .await
        .expect("chrome budget");
    println!(
        "  chrome/135:  request 2 -> {} (untouched by firefox's spending)",
        if chrome.allowed { "allowed" } else { "429" }
    );

    // And the IP dimension: two visitors on DIFFERENT IPs — each gets
    // its own budget, even with the same User-Agent. (The `user`
    // dimension needs an identity, so it's demonstrated in the
    // capstone behind the toy auth map.)
    let ip_rule = Rule {
        limit: 1,
        window: Duration::from_secs(60),
    };
    for ip in ["203.0.113.7", "198.51.100.9"] {
        let key = format!("{KEY_PREFIX}:ip:{ip}");
        let first = sliding_window_check(conn, &key, &ip_rule)
            .await
            .expect("ip budget");
        let again = sliding_window_check(conn, &key, &ip_rule)
            .await
            .expect("ip budget");
        println!(
            "  {ip}: request 1 -> {}, request 2 -> {} (limit 1, key rl21:ip:<addr>)",
            if first.allowed { "allowed" } else { "429" },
            if again.allowed { "allowed" } else { "429" }
        );
    }

    println!();
    println!("Keys are namespaced per dimension (rl21:ua:<agent>) — same window");
    println!("engine, different visitor. Which dimension to trust is a PRODUCT");
    println!("decision, not a technical one: see the table above.");

    // Exercise 3: the wrong type in the SAME namespace. If some other
    // code (or an earlier version of yours) stored a string under a
    // key the ZSET logic expects, Redis refuses — loudly. Uncomment
    // and run (then comment it back):
    //
    // let _: () = redis::cmd("SET").arg(format!("{KEY_PREFIX}:probe:wrongtype")).arg("oops").query_async(conn).await.unwrap();
    // sliding_window().key(format!("{KEY_PREFIX}:probe:wrongtype")).arg(now_ms()).arg(1000).arg(3).arg("m").invoke_async::<Vec<i64>>(conn).await.unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    "WRONGTYPE": Operation against a key holding the wrong kind of
    //    value script: <sha1 of the Lua source>, on @user_script:2.
    //    (the script's first line — ZREMRANGEBYSCORE — is where the
    //    string key finally trips the type check)

    println!();
}

/// CAPSTONE — the whole lesson as one axum app:
///
///   GET    /health      liveness — EXEMPT from limiting (route_layer
///                       guards only the routes registered before it,
///                       and /health comes after)
///   POST   /articles    create   — limited on all three dimensions
///   GET    /articles    list     — limited on all three dimensions
///
/// The RateLimit middleware checks ip -> user-agent -> user budgets in
/// order; the first exhausted one answers 429 with Retry-After and the
/// X-RateLimit-* headers. On success the response carries the headers
/// of the TIGHTEST budget (the one closest to exhausted) — that's the
/// number clients should plan around.
///
/// The self-test drives the router oneshot (tower, Lessons 16/18/19/20)
/// and FLUSHDBs between scenarios so each dimension's budget is proven
/// in isolation — which means varying the OTHER dimensions' values per
/// request, so only the dimension under test accumulates.
async fn capstone(conn: &ConnectionManager) {
    println!("== 5. Capstone: one middleware, three budgets, honest 429s ==");

    let limiter = RateLimiter {
        conn: conn.clone(),
        rules: Rules {
            ip: Some(Rule {
                limit: 4,
                window: Duration::from_secs(10),
            }),
            user_agent: Some(Rule {
                limit: 3,
                window: Duration::from_secs(10),
            }),
            user: Some(Rule {
                limit: 6,
                window: Duration::from_secs(10),
            }),
        },
    };
    let app = build_app(limiter);

    // -- Scenario A: the IP budget. One IP, a FRESH user-agent and a
    //    FRESH (unknown -> anonymous) user per request, so only the IP
    //    counter accumulates: 4 allowed, the 5th is 429.
    println!("  -- A: ip budget (4/10s): one IP, fresh UA+user each request");
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut conn.clone())
        .await
        .expect("flush");
    for i in 0..5 {
        show(
            app.clone(),
            Method::POST,
            "/articles",
            &[
                ("content-type", "application/json"),
                ("x-forwarded-for", "203.0.113.7"),
                ("user-agent", &format!("probe-ua-{i}")),
                ("authorization", &format!("Bearer tok-anon-{i}")),
            ],
            json_body(i),
        )
        .await;
    }

    // -- Scenario B: the User-Agent budget. One UA, a FRESH IP and an
    //    anonymous user per request: 3 allowed, the 4th is 429.
    println!("  -- B: user-agent budget (3/10s): one UA, fresh IP each request");
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut conn.clone())
        .await
        .expect("flush");
    for i in 0..4 {
        show(
            app.clone(),
            Method::POST,
            "/articles",
            &[
                ("content-type", "application/json"),
                ("x-forwarded-for", &format!("10.1.0.{i}")),
                ("user-agent", "shared-ua"),
            ],
            json_body(i),
        )
        .await;
    }

    // -- Scenario C: the user budget. One authenticated user, a FRESH
    //    IP and UA per request: 6 allowed, the 7th is 429.
    println!("  -- C: user budget (6/10s): one user, fresh IP+UA each request");
    let _: () = redis::cmd("FLUSHDB")
        .query_async(&mut conn.clone())
        .await
        .expect("flush");
    for i in 0..7 {
        show(
            app.clone(),
            Method::POST,
            "/articles",
            &[
                ("content-type", "application/json"),
                ("x-forwarded-for", &format!("10.2.0.{i}")),
                ("user-agent", &format!("probe-ua-{i}")),
                ("authorization", "Bearer tok-alice"),
            ],
            json_body(i),
        )
        .await;
    }

    // -- And /health is exempt: hammer it while the IP budget is spent.
    println!("  -- health is exempt (route_layer guards only what came before it)");
    show(app, Method::GET, "/health", &[], Vec::new()).await;

    println!();
    println!("  (exercises 5-7 in README.md extend this — the self-test above is");
    println!("   your regression suite: rerun after every change.)");

    println!();
}

/// SERVE MODE — `cargo run -p rate_limiting_redis -- --serve`. Same
/// router as the capstone, real TCP on port 3004 (3000 is Lesson 16's,
/// 3001 Lesson 18's, 3002 Lesson 19's, 3003 Lesson 20's). Runs until
/// Ctrl-C. Serve mode wires ConnectInfo so the IP dimension falls back
/// to the real peer address when no X-Forwarded-For is present.
async fn serve_for_real() {
    let redis_url = redis_url();
    ensure_redis_is_up(&redis_url);
    let conn = connect(&redis_url).await;

    let limiter = RateLimiter {
        conn,
        rules: Rules {
            ip: Some(Rule {
                limit: 10,
                window: Duration::from_secs(10),
            }),
            user_agent: Some(Rule {
                limit: 20,
                window: Duration::from_secs(10),
            }),
            user: Some(Rule {
                limit: 30,
                window: Duration::from_secs(10),
            }),
        },
    };
    let app = build_app(limiter);

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3004").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3004: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (rate-limited) ==");
    println!();
    println!("  GET    /health      liveness (never limited)");
    println!("  POST   /articles    create   (limited: ip/ua/user)");
    println!("  GET    /articles    list     (limited: ip/ua/user)");
    println!();
    println!("  budgets: 10 req/10s per ip, 20/10s per user-agent, 30/10s per user");
    println!("  identity: X-Forwarded-For (first hop) else peer address;");
    println!("            user = Bearer tok-alice | tok-bob | tok-carol (toy map)");
    println!();
    println!(
        "  try:  curl -X POST http://127.0.0.1:3004/articles -H content-type:application/json -d '{{\"title\":\"hi\",\"body\":\"there\"}}'"
    );
    println!("        then rerun it 11 times -> 429 + Retry-After");
    println!("        (simulate other visitors: -H \"x-forwarded-for: 1.2.3.4\")");
    println!();
    println!("serving on http://127.0.0.1:3004 — Ctrl-C to stop");

    // into_make_service_with_connect_info: every request carries the
    // peer's SocketAddr in its extensions — the honest IP, no header
    // needed (and no header to spoof, when you're NOT behind a proxy).
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .unwrap();
}

// ============================================================================
// The limiting engine — dimensions, rules, verdicts, the Lua call
// ============================================================================

/// What a visitor IS, for counting purposes.
#[derive(Clone, Copy, Debug)]
enum Dim {
    Ip,
    UserAgent,
    User,
}

impl Dim {
    fn as_str(self) -> &'static str {
        match self {
            Dim::Ip => "ip",
            Dim::UserAgent => "user-agent",
            Dim::User => "user",
        }
    }
}

/// One budget: `limit` requests per `window`.
#[derive(Clone, Copy)]
struct Rule {
    limit: u32,
    window: Duration,
}

/// The three budgets, each optional (None = that dimension is unlimited).
#[derive(Clone)]
struct Rules {
    ip: Option<Rule>,
    user_agent: Option<Rule>,
    user: Option<Rule>,
}

/// What one sliding-window check decided.
struct Verdict {
    allowed: bool,
    count: i64,
    retry_after_ms: u64,
}

/// One check against the Lua script. `member` must be unique per
/// request (ZADD re-scores existing members instead of adding) — hence
/// the timestamp + atomic counter.
async fn sliding_window_check(
    conn: &mut ConnectionManager,
    key: &str,
    rule: &Rule,
) -> Result<Verdict, RedisError> {
    let now = now_ms();
    let member = format!("{now}-{}", REQUEST_ID.fetch_add(1, Ordering::Relaxed));
    let reply: Vec<i64> = sliding_window()
        .key(key)
        .arg(now)
        .arg(rule.window.as_millis() as i64)
        .arg(rule.limit as i64)
        .arg(member)
        .invoke_async(conn)
        .await?;
    Ok(Verdict {
        allowed: reply[0] == 1,
        count: reply[1],
        retry_after_ms: reply[2].max(0) as u64,
    })
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock is after 1970")
        .as_millis() as i64
}

// ============================================================================
// The middleware — where the lesson becomes a Layer
// ============================================================================

/// The shared state: a live Redis handle + the budgets. Clone (the
/// ConnectionManager is an Arc) — axum State material (Lessons 16/18/19/20).
#[derive(Clone)]
struct RateLimiter {
    conn: ConnectionManager,
    rules: Rules,
}

/// The middleware itself. Shape: extract the dimensions from the
/// request, check every budget, and either pass the request through
/// (with X-RateLimit-* headers for the tightest budget) or answer 429.
///
/// NOTE ON ORDERING: this runs BEFORE authentication in a real system
/// only for the ip/ua dimensions — the `user` dimension needs a
/// verified identity, so per-user limiting belongs AFTER the auth
/// middleware (Lesson 22). Here the "auth" is a toy token map, so the
/// order doesn't bite — but notice the comment in bearer_user().
async fn rate_limit(State(limiter): State<RateLimiter>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();

    let ip = client_ip(&parts);
    let user_agent = parts
        .headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("unknown")
        .to_string();
    let user = bearer_user(&parts.headers);

    // Check every dimension that has a budget AND a value. Order:
    // cheapest/most universal first — the tightest budget usually
    // bites early, and we save Redis round trips when it does.
    let checks: [(&Dim, Option<&Rule>, String); 3] = [
        (&Dim::Ip, limiter.rules.ip.as_ref(), ip),
        (
            &Dim::UserAgent,
            limiter.rules.user_agent.as_ref(),
            user_agent,
        ),
        (
            &Dim::User,
            limiter.rules.user.as_ref(),
            user.unwrap_or_default(),
        ),
    ];

    let mut tightest: Option<(&Dim, u32, u32)> = None; // (dim, remaining, limit)
    for (dim, rule, value) in checks {
        let (Some(rule), false) = (rule, value.is_empty()) else {
            continue; // no budget, or no identity for this dimension
        };
        let key = format!("{KEY_PREFIX}:{}:{value}", dim.as_str());
        match sliding_window_check(&mut limiter.conn.clone(), &key, rule).await {
            Ok(verdict) => {
                if !verdict.allowed {
                    return rate_limited(dim, rule, &verdict);
                }
                let remaining = (rule.limit as i64 - verdict.count).max(0) as u32;
                if tightest.is_none_or(|(_, rem, _)| remaining < rem) {
                    tightest = Some((dim, remaining, rule.limit));
                }
            }
            Err(err) => {
                // FAIL OPEN: if Redis is down, requests go through
                // un-limited rather than 500ing everyone. Availability
                // over strictness — a deliberate product decision; log
                // it loudly either way.
                eprintln!("rate limiter failing open ({}): {err}", dim.as_str());
            }
        }
    }

    let mut response = next.run(Request::from_parts(parts, body)).await;
    if let Some((dim, remaining, limit)) = tightest {
        let headers = response.headers_mut();
        headers.insert(
            "x-ratelimit-dimension",
            HeaderValue::from_static(dim.as_str()),
        );
        headers.insert("x-ratelimit-limit", HeaderValue::from(limit));
        headers.insert("x-ratelimit-remaining", HeaderValue::from(remaining));
    }
    response
}

/// The 429 contract: Retry-After (HTTP-standard, seconds) + the
/// X-RateLimit-* trio for the dimension that said no + a JSON body
/// that says the same thing for humans.
fn rate_limited(dim: &Dim, rule: &Rule, verdict: &Verdict) -> Response {
    let retry_seconds = verdict.retry_after_ms.div_ceil(1000).max(1);
    let body = Json(RateLimitedBody {
        error: format!("rate limit exceeded for {}", dim.as_str()),
        dimension: dim.as_str(),
        retry_after_seconds: retry_seconds,
    });
    (
        StatusCode::TOO_MANY_REQUESTS,
        [
            ("retry-after", HeaderValue::from(retry_seconds)),
            (
                "x-ratelimit-dimension",
                HeaderValue::from_static(dim.as_str()),
            ),
            ("x-ratelimit-limit", HeaderValue::from(rule.limit)),
            ("x-ratelimit-remaining", HeaderValue::from(0_u32)),
        ],
        body,
    )
        .into_response()
}

/// The IP a request came from: X-Forwarded-For's FIRST hop if present
/// (the original client, as set by the front proxy), else the TCP peer
/// (serve mode only — oneshot self-test requests have no peer), else
/// "unknown". The XFF caveat (only trust it from proxies YOU control)
/// is exercise 6.
fn client_ip(parts: &Parts) -> String {
    if let Some(value) = parts
        .headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        && let Some(first) = value.split(',').next()
    {
        return first.trim().to_string();
    }
    if let Some(ConnectInfo(addr)) = parts.extensions.get::<ConnectInfo<SocketAddr>>() {
        return addr.ip().to_string();
    }
    "unknown".to_string()
}

/// The toy identity: Bearer token -> user id. A REAL system verifies a
/// signature here (JWT) or looks up a session — and rejects unknown
/// tokens BEFORE the limiter ever sees them, so "per user" can't be
/// claimed into existence. This map exists to make the dimension
/// concrete; Lesson 22 replaces it with the real thing.
fn bearer_user(headers: &HeaderMap) -> Option<String> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())?
        .strip_prefix("Bearer ")?
        .trim();
    match token {
        "tok-alice" => Some("alice".to_string()),
        "tok-bob" => Some("bob".to_string()),
        "tok-carol" => Some("carol".to_string()),
        _ => None, // unknown token -> anonymous: the user budget is skipped
    }
}

// ============================================================================
// The capstone app
// ============================================================================

/// What POST /articles accepts.
#[derive(Deserialize)]
struct NewArticle {
    title: String,
    body: String,
}

/// What the API answers with.
#[derive(Serialize)]
struct Article {
    id: u64,
    title: String,
    body: String,
    posted_by: Option<String>,
}

/// The 429 body.
#[derive(Serialize)]
struct RateLimitedBody {
    error: String,
    dimension: &'static str,
    retry_after_seconds: u64,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn build_app(limiter: RateLimiter) -> Router {
    Router::new()
        // route_layer — NOT layer: it wraps only the routes registered
        // BEFORE this call (add it with zero routes and it panics —
        // "Add the routes you want the layer to apply to first"). So
        // /articles comes first and is guarded; /health, registered
        // after, stays exempt. (layer() would wrap everything —
        // one word, different blast radius.)
        .route("/articles", get(list_articles).post(create_article))
        .route_layer(middleware::from_fn_with_state(limiter.clone(), rate_limit))
        .route("/health", get(health))
}

async fn health() -> &'static str {
    "ok"
}

/// Storage is Lesson 19's job — the capstone fakes it with two canned
/// rows so the RATE LIMITING is the only story here.
async fn list_articles() -> Json<Vec<Article>> {
    Json(vec![
        Article {
            id: 1,
            title: "hello, buckets".into(),
            body: "lesson 20 called".into(),
            posted_by: Some("alice".into()),
        },
        Article {
            id: 2,
            title: "on rate limits".into(),
            body: "count fast, share the count".into(),
            posted_by: Some("bob".into()),
        },
    ])
}

async fn create_article(
    headers: HeaderMap,
    Json(new): Json<NewArticle>,
) -> (StatusCode, Json<Article>) {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed) + 1;
    (
        StatusCode::CREATED,
        Json(Article {
            id,
            title: new.title,
            body: new.body,
            posted_by: bearer_user(&headers),
        }),
    )
}

// ============================================================================
// Helpers — config, the connect dance, and the testing harness
// ============================================================================

/// One env var or the lesson default (Lesson 19's pattern). 6399
/// because this machine's 6379 belongs to someone else (WSL).
fn redis_url() -> String {
    std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6399".to_string())
}

/// "redis://127.0.0.1:6399" -> "127.0.0.1:6399"
fn host_port_from_url(url: &str) -> String {
    let without_scheme = url
        .trim_start_matches("redis://")
        .trim_start_matches("rediss://");
    // strip user:pass@ if present, then any /db path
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
/// (Lesson 19's pattern).
fn ensure_redis_is_up(redis_url: &str) {
    let host_port = host_port_from_url(redis_url);
    if server_is_up(&host_port) {
        return;
    }

    eprintln!("nothing is listening on {host_port} — this lesson needs a Redis.");
    eprintln!();
    eprintln!("start Redis (Docker):");
    eprintln!("  docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine");
    eprintln!();
    eprintln!("or point the lesson at any Redis:");
    eprintln!("  PowerShell:  $env:REDIS_URL = \"redis://host:6379\"");
    eprintln!("  bash:        export REDIS_URL=redis://host:6379");
    std::process::exit(1);
}

/// Client::open + ConnectionManager — the two-level shape from section 1.
async fn connect(redis_url: &str) -> ConnectionManager {
    let client = Client::open(redis_url).expect("REDIS_URL is a valid redis:// URL");
    ConnectionManager::new(client)
        .await
        .expect("connected to Redis (the pre-check said it was up)")
}

fn json_body(i: u32) -> Vec<u8> {
    format!(r#"{{"title":"article {i}","body":"body {i}"}}"#).into_bytes()
}

/// Fire ONE request at a router and read the response (Lesson 19's
/// oneshot trick — tower::ServiceExt, no TCP needed). Returns
/// (status, body, headers) — the scenarios below inspect the headers.
async fn drive(app: Router, request: Request) -> (StatusCode, String, HeaderMap) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (
        status,
        String::from_utf8_lossy(&bytes).into_owned(),
        headers,
    )
}

/// The workhorse: fire a request with arbitrary headers and a byte
/// body, get (status, body, headers).
async fn hit(
    app: Router,
    method: &Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Vec<u8>,
) -> (StatusCode, String, HeaderMap) {
    let mut builder = Request::builder().method(method.clone()).uri(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let request = builder.body(Body::from(body)).unwrap();
    drive(app, request).await
}

/// Fire a request AND print it as one line (Lesson 19's capstone
/// session, same idea). Rate-limit responses get an extra line: the
/// budget headers are the story, so they're printed, not hidden.
async fn show(app: Router, method: Method, uri: &str, headers: &[(&str, &str)], body: Vec<u8>) {
    let (status, text, response_headers) = hit(app, &method, uri, headers, body).await;
    let shown = if text.is_empty() {
        "(no body)".to_string()
    } else if text.chars().count() > 96 {
        let head: String = text.chars().take(96).collect();
        format!("{head}...")
    } else {
        text
    };
    println!(
        "  {:<6} {:<11} -> {} {}",
        method.as_str(),
        uri,
        status,
        shown
    );
    if let (Some(remaining), Some(limit), Some(dim)) = (
        response_headers.get("x-ratelimit-remaining"),
        response_headers.get("x-ratelimit-limit"),
        response_headers.get("x-ratelimit-dimension"),
    ) {
        println!(
            "         budget[{}]: {}/{} left{}",
            dim.to_str().unwrap_or("?"),
            remaining.to_str().unwrap_or("?"),
            limit.to_str().unwrap_or("?"),
            if status == StatusCode::TOO_MANY_REQUESTS {
                format!(
                    "  (Retry-After: {}s)",
                    response_headers
                        .get(header::RETRY_AFTER)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("?")
                )
            } else {
                String::new()
            }
        );
    }
}
