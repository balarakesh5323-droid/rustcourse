---
id: async-concurrency-and-arc-mutex
title: Async, Concurrency, Channels & Arc<Mutex<T>>
shortDescription: "`thread::spawn`, `thread::scope`, `mpsc` channels, `Arc<Mutex<T>>`, `async`/`await`, `Future::poll`, `Pin`, and Tokio tasks."
category: async-and-concurrency
difficulty: intermediate
tags:
  - async
  - concurrency
  - Arc
  - Mutex
  - RwLock
  - Future
  - tokio
  - mpsc
aliases:
  - how do I use Arc<Mutex<T>>
  - tokio::spawn
  - Future is not Send
  - async vs threads
prerequisites:
  - smart-pointers-box-rc-refcell
  - lifetimes-and-elision
related:
  - axum-servers-routing-and-handlers
  - postgresql-and-sqlx-crud
projects:
  - 15_async_and_concurrency
  - 16_your_first_axum_server
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Fearless Concurrency
    url: https://doc.rust-lang.org/book/ch16-00-concurrency.html
  - title: Tokio Tutorial - Shared State
    url: https://tokio.rs/tokio/tutorial/shared-state
---

## 1. What Is It?

**Quick Explanation:** Rust achieves fearless concurrency via `Send`/`Sync` compile-time checks. For OS threads, use `std::thread::spawn`, `thread::scope`, `mpsc` channels, or `Arc<Mutex<T>>`. For high-concurrency I/O, `async fn` compiles to a pull-based `Future` state machine driven by an executor like Tokio (`tokio::spawn`, `.await`).

**Deep Dive:** `Arc<T>` safely shares ownership across threads (`Send + Sync` when `T: Send + Sync`), and `Mutex<T>` / `RwLock<T>` synchronize interior mutation via RAII guards. In `async` Rust, `Future::poll(Pin<&mut Self>, &mut Context)` drives tasks cooperatively: tasks yield at `.await` when `Poll::Pending` and resume when woken. Crucially, multi-threaded executors require futures to be `Send`, which means never holding a `std::sync::MutexGuard` across `.await`.

## 2. Why Does Rust Provide It?

Data races are undefined behavior in C/C++. Rust rejects data races and non-thread-safe sharing (`Rc` across threads) at compile time while keeping async overhead down to a compact state machine.

## 3. When Should I Use It?

- **Channels (`mpsc`, `oneshot`):** Decoupled producer/consumer pipelines, background workers, shutdown signals.
- **`std::thread::scope`:** Parallel CPU work borrowing local stack data with zero cloning.
- **`Arc<Mutex<T>>`:** Short, fast in-memory shared state across threads or Axum handlers.
- **`async` / Tokio:** Network servers, PostgreSQL, Redis, S3 I/O concurrency.

## 4. When Should I Avoid It?

- Avoid wrapping everything in `Arc<Mutex<T>>` when message passing (`mpsc`), lock-free atomics (`AtomicU64`), or `PgPool`/`ConnectionManager` (already internally pooled & `Clone`) works better.
- Avoid running CPU-heavy cryptography (Argon2id) or `std::thread::sleep` on Tokio async worker threads—use `tokio::task::spawn_blocking`.

## 5. Basic Syntax

```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0_u64));
let worker = Arc::clone(&counter);
std::thread::spawn(move || {
    *worker.lock().expect("mutex") += 1;
})
.join()
.expect("thread");
```

## 6. Detailed Syntax

- **Short-scoped lock pattern (safe with `.await`):**
  ```rust
  let snapshot = { state.lock().expect("lock").clone() }; // guard drops here
  send_over_network(snapshot).await;
  ```
- **Scoped threads:** `thread::scope(|s| { s.spawn(|| read(&local_vec)); });` joins automatically before returning.
- **Timeouts & cancellation:** `tokio::time::timeout(Duration::from_secs(5), fut).await` drops the future cleanly on expiry.

## 7. Practical Examples

### [Repository Excerpt] Scoped Threads, `Arc<Mutex<T>>` & Manual `Future::poll` (`lessons/15_async_and_concurrency/src/main.rs#L116-L130, L182-L201, L357-L372`)

```rust
let names = vec![String::from("alice"), String::from("bob")];
thread::scope(|s| {
    for name in &names {
        s.spawn(move || println!("  hello, {name}"));
    }
});

struct Tick { polls: u32 }

impl Future for Tick {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        self.polls += 1;
        if self.polls >= 3 { Poll::Ready(self.polls) } else { Poll::Pending }
    }
}
```

### [Repository Excerpt] Short-Scoped Lock in Axum (`lessons/16_your_first_axum_server/src/main.rs#L453-L464`)

```rust
impl TaskStore {
    fn add(&self, title: String) -> Task {
        let mut state = self.state.lock().unwrap();
        state.next_id += 1;
        let task = Task { id: state.next_id, title, done: false };
        state.tasks.push(task.clone());
        task
    }
}
```

## 8. Line-by-Line Explanation

1. `thread::scope(|s| ...)` — Guarantees all spawned threads finish before `names` goes out of scope, eliminating `'static` requirements.
2. `TaskStore::add` — Acquires `Mutex`, updates `Vec<Task>`, and drops `MutexGuard` when `add` returns—so async handlers never hold the lock across `.await`.

## 9. Common Mistakes

- **Holding `Mutex` across CPU-bound Argon2id (`24_rbac/src/main.rs:1055-1063`, `25_multi_tenancy/src/main.rs:1629-1640`):** Locking the global `Store` while verifying Argon2id passwords blocks all other requests (~50ms per login). Extract the stored hash, drop the lock, verify via `spawn_blocking`, then re-acquire to insert the session!
- **Forgetting to join worker `JoinHandle`s (`15_async_and_concurrency/src/main.rs:286-336`):** Silently drops worker panics and allows unbounded thread spawning if input chunks grow.
- **Forgetting `drop(tx)` on `mpsc`:** Leaves `for msg in rx` hanging forever.

## 10. Compiler Errors and Solutions

- **`error: future cannot be sent between threads safely`**: A `!Send` type (`Rc`, `RefCell`, or `std::sync::MutexGuard`) is held across `.await`. Drop the guard in `{ ... }` before `.await` or use `Arc`.
- **`PoisonError`**: Avoid `.unwrap()` inside lock scopes, or recover/return 500 cleanly.

## 11. Best Practices

- Encapsulate `Mutex<T>` inside synchronous struct methods (like `TaskStore`) so async callers cannot hold guards across `.await`.
- Use `tokio::sync::mpsc` / `oneshot` / `RwLock` only when locks or channels specifically bridge `.await` boundaries.
- Offload CPU-heavy hashing or compression with `tokio::task::spawn_blocking`.

## 12. Performance Considerations

- Uncontended `std::sync::Mutex` is significantly faster than `tokio::sync::Mutex` for microsecond-scale memory updates.
- Use `AtomicU64` / `AtomicUsize` (Lesson 18 `REQUEST_ID`, Lesson 21 `NEXT_ID`) for lock-free counters.

## 13. Security Considerations

- Never hold a shared lock across expensive auth or tenant operations (noisy-neighbor DoS in multi-tenant servers, Lesson 25).
- Always bound spawned tasks, channels (`mpsc::channel(bound)`), and I/O calls (`timeout`).

## 14. Production-Quality Usage

- **Beginner-friendly:** `Arc::new(Mutex::new(data))` with `.lock().unwrap()`.
- **Idiomatic:** Encapsulated sync `Store` methods + `AtomicU64` counters + `tokio::time::timeout`.
- **Production-ready:** Lock-free `PgPool` / `ConnectionManager` handles, `spawn_blocking` for Argon2id, bounded channels, and `tokio::select!` graceful shutdown.

## 15. Related Topics

- [Smart Pointers: Box, Rc & RefCell](/topics/smart-pointers-box-rc-refcell)
- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)

## 16. Official Rust Documentation

- [The Rust Book — Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Tokio Docs — Spawning & Shared State](https://tokio.rs/tokio/tutorial/spawning)
