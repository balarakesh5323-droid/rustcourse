# Lesson 21 — Rate limiting with Redis: IP, User-Agent, user

Lesson 20 gave the backend a bucket for blobs. This lesson gives it a
bouncer: every request gets counted against three budgets — the IP it
came from, the User-Agent it claims, the user it is — and the first
exhausted one answers **429 Too Many Requests** with a `Retry-After`
and the `X-RateLimit-*` headers. The counting lives in Redis because
every request pays for it (it must be FAST) and every server instance
must see the same budget (it must be SHARED). Two modes, like Lessons
16/18/19/20: the guided tour by default, or `--serve` for the same
limited API on `http://127.0.0.1:3004` for real.

## Concepts covered

| Concept | Key idea |
|---|---|
| `Client::open` + `ConnectionManager` | The redis crate's two-level shape: `Client` is config + connection factory (`Clone`); `ConnectionManager` is one live TCP connection, multiplexed across all tasks, that reconnects itself. Clone it per request — it's an `Arc` inside. No pool tuning, no pool exhaustion: the multiplexed connection IS the pool. |
| Fixed window | `INCR` the counter, `EXPIRE key N NX` on the first hit, compare to the limit. Two commands, no locks — and one famous flaw: the window is a hard edge, so a client can spend a full budget at the END of one window and a full budget at the START of the next (2x limit in ~one window). Section 2 demonstrates the shape; section 3 builds the fix. |
| `EXPIRE ... NX` gotcha | Only set the TTL if the key has none, or retries of the first request keep resetting the window. But if the process dies between `INCR` and `EXPIRE`, the key lives forever — the fix is doing both in one script (section 3 does exactly that). |
| Sliding window | Instead of one counter per window, keep a LOG: a ZSET whose members are request timestamps. Prune old entries, count what's left, admit if under the limit. The window slides with the clock — no hard edge, no boundary burst. Cost: one ZSET entry per request (bounded by the limit) instead of one counter. |
| Lua scripts = atomicity | Prune/count/add must not be separable, or two requests interleaving between "count" and "add" both walk in. One `EVAL` runs entirely inside Redis: nothing else executes mid-script, across ALL clients. `Script::new` hashes the source (SHA1, for `EVALSHA`); `invoke_async` re-loads it automatically after a `NOSCRIPT` (e.g. Redis restarted). `Script` owns Strings, so it can't be a `static` — `OnceLock` is the zero-dependency lazy static. |
| Dimensions | "One visitor" has to be NAMED before you can count them. IP: cheap, universal, shared by everyone behind one NAT; `X-Forwarded-For` is a HEADER — only trustworthy from a proxy you control. User-Agent: trivially forgeable — shaping, not identity. User: the real deal, but it only exists AFTER auth, so per-user limiting belongs behind authentication. Keys are namespaced per dimension (`rl21:ip:<addr>`, `rl21:user-agent:<agent>`, `rl21:user:<id>`) — same engine, different visitor. |
| Middleware + `route_layer` | One `from_fn_with_state` middleware checks every budget that has a rule AND a value, cheapest/most-universal first. `route_layer` (not `layer`!) wraps only the routes registered BEFORE the call — it panics with zero routes — so `/articles` comes first and is guarded, `/health` after and stays exempt. |
| The 429 contract | `Retry-After` (HTTP-standard, seconds — when the oldest entry slides out) + `X-RateLimit-limit` / `-remaining` / `-dimension` (for the TIGHTEST budget on success — the number clients should plan around) + a JSON body saying the same for humans. |
| Fail open | If Redis is down, requests go through un-limited rather than 500ing everyone — availability over strictness, a deliberate product decision, logged loudly either way. |
| Capstone self-test | The Lesson 19 harness again: drive the router oneshot (tower, no TCP), `FLUSHDB` between scenarios, and vary the OTHER dimensions per request so only the dimension under test accumulates — each budget proven in isolation. Rerun it as your regression suite after every change. |

## Real-world notes

- **Why Redis, not the process.** An in-process counter is per-instance:
  ten servers means ten budgets, and a rolling deploy resets them.
  Redis is one place all instances talk to, in-memory and
  sub-millisecond — the check has to be cheaper than the request it
  guards.
- **Fixed vs sliding vs token bucket.** Fixed window: one counter,
  cheapest, but the boundary burst. Sliding window (this lesson):
  exact, `Retry-After` falls out naturally, one ZSET entry per request.
  Token bucket / GCRA: two numbers per visitor regardless of traffic
  and smooth output — exercise 5. Pick by how much abuse you're
  buying off, not by fashion.
- **X-Forwarded-For is a header, not a fact.** Anyone can send one.
  Trust it only from a proxy YOU control (which then overwrites, not
  appends, the header); exercise 6 makes the middleware enforce that.
  Without a proxy, the TCP peer address (`ConnectInfo`) is the honest
  IP — serve mode wires it up.
- **NAT is real.** A whole office shares one IP, so a pure IP limit
  bricks the office because of one heavy tab. That's why the lesson
  checks IP AND User-Agent AND user — the tightest budget bites first,
  and no single dimension is trusted alone.
- **Per-user limits need verified identity.** `bearer_user()` here is a
  toy map; a real system verifies a signature (JWT) or looks up a
  session and rejects unknown tokens BEFORE the limiter sees them —
  otherwise "per user" means "per claim", and claims are free.
  (Authentication is Lesson 22.)
- **Cluster note.** On Redis Cluster, all keys for one visitor must
  hash to the same slot or the script can't touch them: use hash tags
  (`rl21:{203.0.113.7}:ip`) or keep one limiter per key-space.
- **Retry-After is a promise to the client.** Well-behaved clients
  (browsers, SDKs, curl's `--retry`) honor it. Compute it from when
  the budget actually refills (the script returns ms until the oldest
  entry slides out) — never a flat constant.
- **Rate limiting is one layer of many.** Also worth having: request
  timeouts, body-size limits, payload validation (Lesson 17), and
  anomaly detection for the distributed-slow-drip case no per-client
  budget catches.

## Run it

First, a Redis. Quickest way (Docker):

```bash
docker run -d --name rustdemo-redis -p 6399:6379 redis:7-alpine
```

(6399 on the host because 6379 is taken on this machine — same story
as Lesson 19's Postgres port. Point `REDIS_URL` at whatever you
choose.) Then, from the repository root:

```bash
cargo run -p rate_limiting_redis             # the guided tour
cargo run -p rate_limiting_redis -- --serve  # the limited API, for real, on :3004
```

The lesson reads `REDIS_URL` when you set it; without it, it uses
`redis://127.0.0.1:6399`. Nothing listening → the lesson prints the
setup commands and exits. (Or press the run button next to `main` in
RustRover.)

While `--serve` is up, spend the IP budget and watch the contract:

```bash
# 11 POSTs -> the 11th is a 429 with Retry-After + X-RateLimit-* headers
1..11 | % { curl.exe -s -o NUL -w "%{http_code} `n" -X POST http://127.0.0.1:3004/articles -H content-type:application/json -d '{\"title\":\"hi\",\"body\":\"there\"}' }

# simulate a different visitor: X-Forwarded-For gets a fresh budget
curl.exe -s -X POST http://127.0.0.1:3004/articles -H "x-forwarded-for: 1.2.3.4" -H content-type:application/json -d '{\"title\":\"hi\",\"body\":\"there\"}'

# /health is exempt — hammer it while the IP budget is spent
curl.exe -s http://127.0.0.1:3004/health
```

## Exercises

1. **The script-builder typo.** In `sliding_window_log()`, uncomment
   the `.argumnet(..)` probe and build. rustc catches the misspelling
   before anything touches the network:
   ``error[E0599]: no method named `argumnet` found for struct ``
   ``ScriptInvocation<'a>` in the current scope`` — the fluent builder
   is the same method-chaining pattern as Lesson 20's S3 builders;
   typos die at compile time. Comment it back.
2. **The string that isn't a number.** In `fixed_window_counter()`,
   uncomment the probe: `SET` a string under a key, then `INCR` it.
   Keys are typed by whatever wrote them first:
   ``called `Result::unwrap()` on an `Err` value: ResponseError: value ``
   ``is not an integer or out of range`` — Redis's own INCR message.
   Comment it back.
3. **The wrong type in the same namespace.** In `dimensions()`,
   uncomment the probe: a string stored under a key the ZSET logic
   expects. The script's first line (`ZREMRANGEBYSCORE`) trips the
   type check:
   ``called `Result::unwrap()` on an `Err` value: "WRONGTYPE": ``
   ``Operation against a key holding the wrong kind of value script: ``
   ``<sha1>, on @user_script:2.`` (the sha1 is the fixed Lua source's
   hash — it appears in EVERY such error, which makes it a fingerprint
   for "which script broke"). Comment it back.
4. **The reply type you chose wrong.** In `fixed_window_counter()`,
   uncomment the probe: `INCR` answers an INTEGER; asking for a
   `Vec<i64>` (an ARRAY type) fails the conversion:
   ``called `Result::unwrap()` on an `Err` value: Incompatible type - ``
   ``"Response type not vector compatible." (value was int(1))``.
   (Fun detour: asking for a `String` would SUCCEED — redis 1.x's
   `String` accepts integer replies via `to_string()`. Type
   conversions are permissive in one direction, strict in the other;
   the tour's `expect`s are what catch the rest.) Comment it back.
5. **Token bucket.** Replace the ZSET log with a token bucket in one
   Lua script: state = `{tokens, last_refill}`, refill at
   `rate` tokens/sec up to `capacity`, spend one token per request —
   two numbers per visitor instead of one entry per request, and
   smooth output instead of window-edge bursts. Keep the same
   `{allowed, count, retry_after_ms}` reply shape so the middleware
   doesn't change; `retry_after` = ms until the next token refills.
   Verify in the capstone: a burst of `capacity` allowed, then 429,
   then allowed again after ~1/rate seconds.
6. **Trusted proxies.** `client_ip()` trusts `X-Forwarded-For` from
   anyone — fine behind a proxy you control, spoofable from the
   internet. Make it trust XFF only when the TCP peer (`ConnectInfo`)
   is on a trusted list (env `TRUSTED_PROXIES`, comma-separated IPs,
   default empty = trust nothing). The oneshot self-test requests have
   no peer — inject one with
   `Request::builder().extension(ConnectInfo(SocketAddr))` so the
   scenarios keep working, and add a scenario where a spoofed XFF from
   an untrusted peer is IGNORED (budget charged to the peer, not the
   header).
7. **Per-route budgets (stretch).** Writes are more expensive than
   reads: give `POST /articles` a stricter budget (say 2/10s) than
   `GET /articles`. axum's `route_layer` on a `MethodRouter` wraps
   only that router's methods — or nest a Router. Verify with the
   self-test: hammer POSTs until 429, then one GET still comes back
   200. Rerun the whole capstone as your regression suite.

## What's next

Counting is done; identity is still a toy. The `user` dimension in
this lesson trusts `Bearer tok-alice` because there's nothing better
to trust — Lesson 22 fixes that: authentication done properly
(passwords hashed, sessions or JWTs issued, tokens verified on every
request as an extractor + middleware pair, the pattern Lesson 18 only
pretended at), with role-based gates on the destructive routes. Once
that lands, this lesson's per-user budget finally means *per user* —
and the two lessons compose into the shape every real API has:
authenticate, then limit, then serve.