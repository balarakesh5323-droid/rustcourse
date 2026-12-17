---
id: redis-rate-limiting-and-lua
title: Redis Rate Limiting, Lua Scripts & ConnectionManager
shortDescription: Multiplexed `ConnectionManager`, atomic Lua ZSET sliding windows cached via `OnceLock<Script>`, multi-dimension budgets, and fail-open middleware.
category: rust-backend-development
difficulty: advanced
tags:
  - redis
  - rate-limiting
  - lua
  - OnceLock
  - middleware
aliases:
  - Redis rate limiter
  - sliding window
  - ConnectionManager
prerequisites:
  - axum-middleware-and-extractors
  - async-concurrency-and-arc-mutex
related:
  - jwt-authentication-and-argon2
  - multi-tenancy-architecture
projects:
  - 21_rate_limiting_redis
lastUpdated: "2026-12-17"
officialDocs:
  - title: redis Crate Documentation
    url: https://docs.rs/redis/latest/redis/
  - title: Redis Sorted Sets (ZSET)
    url: https://redis.io/docs/latest/develop/data-types/sorted-sets/
---

## 1. What Is It?

**Quick Explanation:** Distributed rate limiting coordinates request budgets across multiple API instances using Redis. `redis::aio::ConnectionManager` provides a clonable, auto-reconnecting async handle, while a Lua script cached in `OnceLock<redis::Script>` executes a sliding-window log atomically in one network round-trip.

**Deep Dive:** Fixed-window counters (`INCR` + `EXPIRE`) suffer from 2× boundary bursts at window edges. A Redis Sorted Set (ZSET) sliding window trims timestamps older than `now - window_ms`, checks `ZCARD < limit`, inserts a unique member (`timestamp:request_id`), and refreshes `PEXPIRE` atomically inside Redis's single-threaded Lua VM (`EVALSHA`). An Axum `route_layer` checks IP, User-Agent, and User dimensions and emits `X-RateLimit-*` + `Retry-After` headers.

## 2. Why Does Rust Provide It?

Combining `OnceLock<Script>` (`EVALSHA` caching), `ConnectionManager` multiplexing, and explicit `let-else` / `match` error handling lets Rust enforce multi-dimension rate limits with sub-millisecond overhead and deliberate fail-open or fail-closed outage behavior.

## 3. When Should I Use It?

- Public HTTP APIs, login/OTP endpoints (brute-force protection), per-tenant quotas.
- **Sliding-window Lua:** When smooth burst protection matters and single-RTT atomicity is required.
- **Fail-open (`Err` logs & allows):** General read endpoints where Redis downtime shouldn't take down the entire API.

## 4. When Should I Avoid It?

- Avoid fail-open on high-security endpoints like `/login` or `/forgot-password`—consider fail-closed or an in-memory fallback limiter during Redis outages.
- Avoid `INCR` + separate `EXPIRE` without `NX` (race condition could leave keys without a TTL!).

## 5. Basic Syntax

```rust
static SLIDING_WINDOW: OnceLock<Script> = OnceLock::new();

fn sliding_window() -> &'static Script {
    SLIDING_WINDOW.get_or_init(|| Script::new(SLIDING_WINDOW_LUA))
}
```

## 6. Detailed Syntax

- **Key exemption via `route_layer`:** Register `/articles` *before* `.route_layer(from_fn_with_state(limiter, rate_limit))` and `/health` *after* so probes never get 429s.
- **Tightest remaining budget:** Track `tightest.is_none_or(|(_, rem, _)| remaining < rem)` across IP/UA/User dimensions so response headers advertise the tightest active limit.

## 7. Practical Examples

### [Repository Excerpt] Lua Sliding Window & Fail-Open Middleware (`lessons/21_rate_limiting_redis/src/main.rs#L95-L118, L740-L764`)

```rust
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

for (dim, rule, value) in checks {
    let (Some(rule), false) = (rule, value.is_empty()) else {
        continue;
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
        Err(err) => eprintln!("rate limiter failing open ({}): {err}", dim.as_str()),
    }
}
```

## 8. Line-by-Line Explanation

1. `ZREMRANGEBYSCORE` → `ZCARD` → `ZADD` inside one Lua script runs atomically on Redis with zero race conditions between check and insert.
2. `OnceLock<Script>` initializes the SHA-1 digest once and uses `EVALSHA` on subsequent invocations.
3. `Err(err) => eprintln!(...)` implements explicit fail-open behavior so a Redis blip doesn't drop legitimate traffic.

## 9. Common Mistakes

- **Spoofable `X-Forwarded-For` (`21_rate_limiting_redis/src/main.rs:810-823`):** Blindly trusting `X-Forwarded-For` lets any attacker rotate fake IPs—worse, sending an empty `X-Forwarded-For: ""` yields `""`, which hits `value.is_empty()` (`L742`) and bypasses the IP limiter completely!
- **Unchecked reply slice indexing (`src/main.rs:677-679`):** `reply[0]..reply[2]` panics if Lua returns fewer than 3 elements; destructure `(i64, i64, i64)` directly with `redis::FromRedisValue`.
- **Tour vs middleware prefix mismatch (`src/main.rs:350` vs `L745`):** Tour uses `rl21:ua:` while middleware uses `rl21:user-agent:`.

## 10. Compiler Errors and Solutions

- **`E0277: ConnectionManager doesn't implement Clone` (older redis crates)**: Ensure `redis = { version = "1", features = ["tokio-comp", "connection-manager"] }`.
- **`Missing ConnectInfo<SocketAddr>` at runtime**: Serve the app with `app.into_make_service_with_connect_info::<SocketAddr>()`.

## 11. Best Practices

- Only read `X-Forwarded-For` when the peer socket IP (`ConnectInfo<SocketAddr>`) belongs to a configured trusted reverse proxy; fallback to peer IP if header is empty/invalid.
- Deserialise Lua script return tuples as `(i64, i64, i64)` instead of `Vec<i64>` indexing.
- Add `assert_eq!` assertions to rate-limit tests verifying 429 status, `Retry-After`, and `/health` exemption.

## 12. Performance Considerations

- `EVALSHA` via `OnceLock<Script>` avoids resending Lua source on every request.
- ZSET stores O(limit) members per key; for huge limits (100k+ req/min), token-bucket or GCRA Lua scripts use O(1) memory per key!

## 13. Security Considerations

- Reject or ignore untrusted `X-Forwarded-For` headers so attackers cannot bypass or poison other users' IP buckets.
- Use fail-closed or local fallback rate limiting on `/login` and `/forgot-password`.

## 14. Production-Quality Usage

- **Beginner-friendly:** Fixed-window `INCR` + `EXPIRE` trusting `X-Forwarded-For`.
- **Idiomatic:** `OnceLock<Script>` Lua sliding window + `route_layer` exemption.
- **Production-ready:** Trusted-proxy IP extraction (never skipping empty headers), `(i64, i64, i64)` typed Lua return, token-bucket/GCRA for high limits, and per-route fail-open vs fail-closed policy.

## 15. Related Topics

- [Axum Middleware & Extractors](/topics/axum-middleware-and-extractors)
- [JWT Authentication & Argon2id](/topics/jwt-authentication-and-argon2)

## 16. Official Rust Documentation

- [redis-rs Documentation](https://docs.rs/redis/latest/redis/)
- [Redis Lua Scripting](https://redis.io/docs/latest/develop/interact/programmability/eval-intro/)
