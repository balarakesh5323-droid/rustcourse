# Lesson 32 — Advanced Concurrency Traits

Covers `Send` and `Sync` auto-traits, `std::sync::atomic` types & memory ordering (`Relaxed`, `Acquire`, `Release`, `SeqCst`), deadlock prevention via consistent lock ordering, and a bounded `ThreadPool` with graceful `Drop`. *(Builds on Lesson 15.)*

## Concepts Covered

- **`Send` & `Sync`:** Compile-time marker traits (`ThreadPool` verified via `const` assertions).
- **Atomics & Memory Ordering:** Lock-free counters (`AtomicUsize`) and shutdown flags (`AtomicBool`) using `Acquire`/`Release` pairs.
- **Scoped lock inside `ThreadPool`:** Releases `Mutex<Receiver<Job>>` before invoking `job()` so workers execute concurrently rather than serializing!
- **Deadlock prevention:** Address-ordered dual-mutex acquisition (`transfer_ordered`).

## Exercises

1. Add a `wait_idle` or bounded `sync_channel` backpressure option to `ThreadPool`.
2. Benchmark `AtomicUsize` vs `Mutex<usize>` under 4-thread contention.

## Official Documentation

- [The Rustonomicon — Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
- [Rust Standard Library — `std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)
