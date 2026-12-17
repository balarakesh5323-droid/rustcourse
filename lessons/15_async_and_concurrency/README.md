# Lesson 15 — Async and Concurrency: Threads, Messages, and Futures

Lesson 13 promised the payoff for `'static`; Lesson 14 pointed here with
`Arc<Mutex<T>>`. This lesson covers both concurrency models with **zero
dependencies** — std threads, channels, shared state, and async built
from `std::future` primitives including a toy executor you write yourself.

## Concepts covered

| Concept | Key idea |
|---|---|
| Concurrency vs parallelism | Concurrency = independent parts can overlap (structuring); parallelism = literally simultaneous (cores). Async is concurrency, never speed. |
| `thread::spawn` | Real OS threads. The closure must be `'static` + own its data — Lesson 13's promise and Lesson 12's `move`, cashed. |
| `join` | Waits for the thread; returns `Result` — a panicking worker becomes an `Err` in the parent. |
| `thread::scope` | Scoped threads: borrow data owned outside the scope, because the scope joins everything before it ends. No `move`, no `'static`. |
| mpsc channels | "Share memory by communicating." `Sender::clone` = many producers; the channel closes when the LAST sender drops. |
| `Receiver` as iterator | Lesson 12's trick: `for message in rx` blocks until the next message and ends when all senders are gone — draining it proves every worker finished, no `join` needed. |
| `Arc<Mutex<T>>` | Lesson 14's `Rc<RefCell<T>>`, threaded: `Arc` = atomic refcount, `Mutex` = locking instead of runtime borrow counters. `lock()` returns a guard; the lock releases on drop. |
| Poisoning | `lock()` returns `Result` because a panicking thread can poison the mutex — decide what that means in your code. |
| Send/Sync | The marker traits that make Lesson 05's rules hold across threads: `Rc`/`RefCell` are deliberately neither; `Arc`/`Mutex` are. |
| `async fn` = lazy | Calling it builds a FUTURE; nothing runs until driven. Lesson 12's iterator trick, again. |
| `.await` | "Wait for this future, give me its value" — only inside async contexts. |
| The poll protocol | `poll(&mut Context) -> Poll::Ready(v) | Poll::Pending`; futures register a Waker and the executor polls again when woken. `Tick` here needs 3 polls. |
| Toy executor | `block_on` — poll, and on Pending `yield_now`. Real executors (tokio) park the thread and wake on IO events; the protocol is identical. |
| Capstone | Lesson 09's word count, parallelized: chunk → `move` threads → owned results → channel → merge. Split the work differently; the result is identical. |

## Real-world notes

- Choose by the workload: CPU-bound → threads (`chunk`-style splits, like the capstone). Many concurrent waits (thousands of sockets/timers) → async. IO-bound-but-few → threads are fine too.
- The `drop(tx)` before draining `rx` is load-bearing: the iterator only ends when every sender is gone. Forgetting it deadlocks — a classic.
- Scoped threads are usually the nicer default: no `'static` dance for short-lived parallel work.
- `Mutex` guards are per-thread like `RefCell` guards — hold them briefly, never across `.await` points in async code (use async-aware locks there).
- Poisoning: a std `Mutex` stays locked after a worker panics. Real code decides: `.unwrap()` (crash fast), match (degrade gracefully), or avoid shared mutable state altogether (channels — the capstone's choice).
- Nothing here is "the future of Rust": `tokio`/`async-std` wrap exactly these primitives (futures, executors, `Arc<Mutex>`, channels). Learn the std shape once; the ecosystems are variations on it.

## Run it

From the repository root:

```bash
cargo run -p async_and_concurrency
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The `'static` wall.** In `threads()`, uncomment the first probe and
   read `error[E0373]`: "closure may outlive the current function, but it
   borrows `data`" — then read the commented fix below it (Lesson 12's
   `move`, cashed). Comment both back.
2. **Scope rules.** In `scoped_threads()`, add a second scoped thread
   that tries `names.push(String::from("carol"))` while the first loop
   holds `&names` — golden rule 1 across threads: one `&mut` XOR any
   number of `&`. Read the error, comment it back.
3. **The deadlock.** In `channels()`, comment out the `drop(tx)` line and
   watch the program hang — the receiver waits forever for a sender that
   never closes. Stop it with Ctrl-C, then restore the `drop`.
4. **Send bounds.** In `shared_state()`, uncomment the `Rc` probe and
   read `error[E0277]`: "`Rc<i32>` cannot be sent between threads safely"
   — the compiler pointing at `Arc`. Comment it back.
5. **Guards.** In `shared_state()`, hold the lock guard explicitly in a
   variable (like Lesson 14's borrow guards), print the value from it,
   and note when the lock releases (drop). Then try locking twice in the
   same scope and watch the hang.
6. **The async wall.** In `async_basics()`, uncomment the `not_async`
   probe and read `error[E0728]`: "`await` is only allowed inside `async`
   functions and blocks" — then make it work by marking `not_async` as
   `async` and driving it with `block_on`. Comment it back.
7. **Write your own future.** Copy `Tick` as `Countdown` counting DOWN
   from 5 (Poll::Ready when it hits 0), drive it with `block_on`, and
   print how many polls it took. (It should be 5.)
8. **Capstone variations.** Change `chunks(4)` to `chunks(8)` and to
   `chunks(1)` — the counts must not change (the work split differs, the
   result doesn't). Then try `chunks(words.len())` — one worker, no
   parallelism: same answer, which is the point of the exercise.

## What's next

Lesson 16: your first axum server — build something real: a tiny web
service, running on everything above (async fns, `Arc<Mutex<T>>`, `move`
closures, `'static`).