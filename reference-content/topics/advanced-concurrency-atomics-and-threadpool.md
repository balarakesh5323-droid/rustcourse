---
id: advanced-concurrency-atomics-and-threadpool
title: Advanced Concurrency — Send/Sync, Atomics & Thread Pools
shortDescription: "`Send` & `Sync` semantics, `std::sync::atomic` memory orderings (`Acquire`/`Release`/`SeqCst`), deadlock-free lock ordering, and a bounded `ThreadPool`."
category: async-and-concurrency
difficulty: advanced
tags:
  - send
  - sync
  - atomics
  - thread-pool
  - deadlock
  - memory-ordering
aliases:
  - Send and Sync
  - atomic ordering
  - thread pool
prerequisites:
  - async-concurrency-and-arc-mutex
related:
  - unsafe-rust-and-ffi
projects:
  - 32_advanced_concurrency
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rustonomicon - Send and Sync
    url: https://doc.rust-lang.org/nomicon/send-and-sync.html
  - title: std::sync::atomic
    url: https://doc.rust-lang.org/std/sync/atomic/index.html
---

## 1. What Is It?

**Quick Explanation:** `Send` (safe to move across threads) and `Sync` (safe to share `&T` across threads) enforce thread safety at compile time. `std::sync::atomic` provides lock-free primitives (`AtomicUsize`, `AtomicBool`) with memory orderings, and a bounded `ThreadPool` reuses worker threads via `mpsc` + `Drop` joining.

**Deep Dive:** Spawning an unbounded OS thread per task exhausts memory and scheduler capacity. A bounded `ThreadPool` spawns `N` workers sharing `Arc<Mutex<mpsc::Receiver<Job>>>`—crucially scoping the mutex lock solely around `recv()` and dropping the guard *before* running `job()`, so workers execute in true parallel!

## 2. Why Does Rust Provide It?

Compile-time `Send`/`Sync` bounds catch data races before tests even run, while atomics and bounded pools deliver predictable multi-core throughput without lock contention.

## 3. When Should I Use It?

- **Atomics (`AtomicUsize` / `AtomicBool`):** Counters, request IDs, shutdown flags, metrics.
- **Bounded `ThreadPool`:** Fixed worker concurrency for CPU tasks without unbounded thread creation.
- **Address-ordered lock acquisition:** Anytime a function must lock two `Mutex`es simultaneously (`transfer_ordered`).

## 4. When Should I Avoid It?

- Avoid rolling your own `unsafe impl Send/Sync` unless encapsulating verified thread-safe primitives with a documented safety proof.

## 5. Basic Syntax

```rust
let done = AtomicUsize::new(0);
done.fetch_add(1, Ordering::Release);
let count = done.load(Ordering::Acquire);
```

## 6. Detailed Syntax

- **Memory orderings:**
  - `Relaxed`: atomicity only (standalone counters/IDs).
  - `Acquire` / `Release`: establishes happens-before synchronization across threads (flags, completion counters).
  - `SeqCst`: total global ordering across all threads.

## 7. Practical Examples

### [Repository Excerpt] Parallel `ThreadPool` Worker Loop (`lessons/32_advanced_concurrency/src/lib.rs#L30-L47`)

```rust
loop {
    let msg = {
        let guard = rx.lock().unwrap_or_else(|p| p.into_inner());
        guard.recv()
    };
    match msg {
        Ok(job) => {
            job();
            done.fetch_add(1, Ordering::Release);
        }
        Err(_) => break,
    }
}
```

## 8. Line-by-Line Explanation

1. `let msg = { let guard = rx.lock()...; guard.recv() };` — Drops `MutexGuard` immediately after popping a job so other workers can dequeue concurrently while `job()` runs.
2. `Err(_) => break` — Exits cleanly when `ThreadPool::drop` closes the `mpsc::Sender`.

## 9. Common Mistakes

- **Holding `Mutex<Receiver>` across `job()`:** Writing `if let Ok(job) = rx.lock().unwrap().recv() { job(); }` (without dropping the temporary guard!) serializes the entire thread pool!
- **Inconsistent lock order (`Mutex A` then `B` vs `B` then `A`):** Causes classic AB-BA deadlocks.

## 10. Compiler Errors and Solutions

- **`E0277: Rc<T> cannot be sent between threads safely`**: Replace `Rc` with `Arc`.

## 11. Best Practices

- Keep lock scopes minimal (`{ ... }`) and acquire multiple locks in deterministic address or ID order.
- Join all worker handles in `Drop` so background threads never outlive pool teardown.

## 12. Performance Considerations

- Atomics avoid OS mutex syscalls for counters and flags; `Relaxed` works for pure metrics, `Acquire`/`Release` for state coordination.

## 13. Security Considerations

- Bound queue sizes (`mpsc::sync_channel(bound)`) under untrusted job submission to enforce backpressure and prevent OOM.

## 14. Production-Quality Usage

- **Beginner-friendly:** `thread::spawn` per item in a loop.
- **Idiomatic:** Bounded `ThreadPool` with scoped `recv()` lock + `Drop` join.
- **Production-ready:** Bounded `sync_channel` backpressure, `Acquire`/`Release` atomics, `catch_unwind` around worker jobs, and deterministic lock ordering.

## 15. Related Topics

- [Async, Concurrency & Arc<Mutex<T>>](/topics/async-concurrency-and-arc-mutex)
- [Unsafe Rust & FFI](/topics/unsafe-rust-and-ffi)

## 16. Official Rust Documentation

- [The Rust Book — Building a Multithreaded Web Server](https://doc.rust-lang.org/book/ch21-00-final-project-a-web-server.html)
- [std::sync::atomic::Ordering](https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html)
