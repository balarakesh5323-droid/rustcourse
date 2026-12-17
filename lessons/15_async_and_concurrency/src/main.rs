// ============================================================================
// Lesson 15 — Async and Concurrency
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p async_and_concurrency
//
// Lesson 13 promised it ("thread APIs require 'static captures"), Lesson
// 14 pointed here ("Arc<Mutex<T>> is the multi-threaded cousin"). This
// lesson delivers BOTH halves:
//
//   CONCURRENCY — the std toolkit, zero dependencies:
//     - threads: spawn/join, 'static + move (Lessons 12/13 callbacks)
//     - scoped threads: borrowing across threads
//     - channels: message passing (mpsc)
//     - shared state: Arc<Mutex<T>> (Lesson 14's Rc<RefCell<T>>, threaded)
//   ASYNC — the other model, for MANY concurrent waits:
//     - async fn = a lazy future (Lesson 12's iterator trick, again)
//     - .await, the poll protocol (Ready/Pending), wakers
//     - a 15-line toy executor you write yourself (block_on)
//   CAPSTONE — Lesson 09's word-frequency counter, parallelized
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;

fn main() {
    why_concurrency();
    threads();
    scoped_threads();
    channels();
    shared_state();
    async_basics();
    poll_protocol();
    capstone_parallel_word_count();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// WHY CONCURRENCY — doing things at once instead of strictly in order.
/// Two goals people conflate:
///
///   - PARALLELISM — literally simultaneous execution (multiple cores).
///   - CONCURRENCY — structuring work so independent parts can overlap,
///     even on one core (waiting on IO while computing something else).
///
/// std gives you three tools — no dependencies:
///
///   1. THREADS       — real OS threads (std::thread)
///   2. CHANNELS      — message passing (std::sync::mpsc)
///   3. SHARED STATE  — Arc<Mutex<T>> (Lesson 14's Rc<RefCell<T>>, threaded)
///
/// Plus ASYNC/AWAIT — a fourth model for many concurrent WAITS, built on
/// futures you drive yourself. And the ownership rules still apply: the
/// compiler enforces them across thread boundaries via the Send/Sync
/// marker traits (Rc/RefCell are neither; Arc/Mutex are).
fn why_concurrency() {
    println!("== Why concurrency ==");

    println!("  threads      — parallelism: real cores, real speedups");
    println!("  channels     — 'share memory by communicating'");
    println!("  Arc<Mutex>   — 'communicate by sharing memory'");
    println!("  async/await  — one thread juggling MANY waits (not faster, just more concurrent)");
    println!();
    println!("Golden rule reminder: async is NOT for speed. CPU-bound work ->");
    println!("threads. Thousands of IO waits -> async. Both can live in one app.");

    println!();
}

/// THREADS — thread::spawn starts a real OS thread. The closure must be
/// 'static (Lesson 13's promise, cashed): a thread outlives the function
/// that spawned it, so it can only OWN its data — which is exactly why
/// Lesson 12's `move` closures exist.
fn threads() {
    println!("== Threads: spawn and join ==");

    let handle = thread::spawn(|| {
        println!("  hello from the spawned thread");
        6 * 7 // the closure's return value...
    });
    // ...comes back through join():
    println!("  main got: {}", handle.join().unwrap());
    // join() WAITS for the thread to finish, and returns a Result — a
    // panicking worker becomes an Err here. unwrap turns that into a
    // panic in main: decide what a failed worker means in real code.

    // The 'static rule, enforced — uncomment and read (exercise 1):
    //
    // let data = vec![1, 2, 3];
    // thread::spawn(|| println!("{data:?}"));
    // -> error[E0373]: closure may outlive the current function, but it
    //    borrows `data` (the fix: `move`, below)
    //
    // The fix is Lesson 12's `move` — the closure takes ownership:
    //
    // let data = vec![1, 2, 3];
    // let handle = thread::spawn(move || println!("  thread got: {data:?}"));
    // handle.join().unwrap();

    println!();
}

/// SCOPED THREADS — thread::scope lifts the 'static requirement: threads
/// spawned inside a scope may BORROW data owned outside it, because the
/// scope guarantees every thread finishes before the scope ends.
fn scoped_threads() {
    println!("== Scoped threads: borrowing without 'static ==");

    let names = vec![String::from("alice"), String::from("bob")];

    thread::scope(|s| {
        for name in &names {
            s.spawn(move || println!("  hello, {name}"));
            //  ^^^ `move` captures the loop's `&String` BY COPY — the
            //      reference points into `names`, which outlives the
            //      scope. Still no 'static, no data cloned.
        }
    }); // <- the scope joins every thread HERE; `names` is still fine

    println!("  names intact after the scope: {names:?}");

    // Borrow rules still apply inside the scope — golden rule 1 (Lesson
    // 05) is enforced across threads too. Exercise 2.

    println!();
}

/// CHANNELS — message passing: senders hand values to a receiver.
/// "Do not communicate by sharing memory; share memory by communicating."
/// mpsc = multiple producers, one consumer.
fn channels() {
    println!("== Channels: mpsc (multiple producers, one consumer) ==");

    let (tx, rx) = mpsc::channel();

    // Two producers — each owns a sender CLONE:
    let tx1 = mpsc::Sender::clone(&tx);
    thread::spawn(move || {
        tx1.send(String::from("from thread 1")).unwrap();
    });
    let tx2 = mpsc::Sender::clone(&tx);
    thread::spawn(move || {
        tx2.send(String::from("from thread 2")).unwrap();
    });
    drop(tx); // the ORIGINAL sender must go — then the channel closes
    // once every clone is dropped, and rx's iterator ends
    // (exercise 3: comment this drop out and watch it hang)

    // The receiver IS an iterator (Lesson 12!) — it blocks until the next
    // message arrives, and ends when ALL senders are gone. No join()
    // needed: draining rx proves every worker finished.
    for message in rx {
        println!("  received: {message}");
    }

    // Exercise 3: remove the `drop(tx)` line and watch what happens.

    println!();
}

/// SHARED STATE — Arc<Mutex<T>>: Lesson 14's Rc<RefCell<T>>, rebuilt for
/// threads. The comparison is exact:
///
///     single-threaded            multi-threaded
///     Rc<RefCell<T>>      ->     Arc<Mutex<T>>
///
/// Arc = atomically reference-counted Rc. Mutex<T> = a RefCell whose
/// borrow rules are enforced by LOCKING instead of runtime counters.
fn shared_state() {
    println!("== Shared state: Arc<Mutex<T>> ==");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..5 {
        let counter = Arc::clone(&counter); // each thread owns an Arc clone
        let handle = thread::spawn(move || {
            // lock() takes the mutex and hands back a GUARD (Lesson 14's
            // guard pattern — the lock releases when the guard drops).
            // Result because a panicking thread can POISON the mutex:
            *counter.lock().unwrap() += 1;
            println!("  thread {i} incremented (order varies — that's concurrency)");
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap(); // wait for every worker
    }

    println!("  final counter: {}", *counter.lock().unwrap());

    // Why Arc and not Rc? Threads need 'static + Send data (Lesson 13).
    // Rc/RefCell are deliberately NEITHER — uncomment and read
    // (exercise 4):
    //
    // let data = std::rc::Rc::new(5);
    // thread::spawn(move || println!("{data:?}"));
    // -> error[E0277]: `Rc<i32>` cannot be sent between threads safely
    //    (`Rc` is not `Send` — only `Arc` is)
    //
    // Exercise 5: hold the lock guard explicitly across statements.

    println!();
}

/// ASYNC BASICS — an `async fn` doesn't run when you call it; it returns
/// a FUTURE: a lazy description of the work. Sound familiar? It's
/// Lesson 12's iterator trick again — nothing happens until something
/// DRIVES it. Here the driver is a tiny executor you write yourself.
fn async_basics() {
    println!("== Async: futures are lazy, like iterators ==");

    // Calling an async fn builds a future — the body has NOT run:
    let future = traced("compute");
    println!("  future built — nothing ran yet");

    // block_on drives it to completion (the executor is at the bottom):
    let value = block_on(future);
    println!("  block_on -> {value}");

    // .await works INSIDE async code — "wait for this future, give me
    // its value". Async fns composing async fns:
    let sum = block_on(add_traced());
    println!("  add_traced() -> {sum}");

    // async BLOCKS are futures too, without a named fn:
    let immediate = block_on(async { 20 + 22 });
    println!("  async block -> {immediate}");

    // .await needs an async context — uncomment and read (exercise 6):
    //
    // fn not_async() -> u32 {
    //     traced("x").await
    //     // -> error[E0728]: `await` is only allowed inside `async`
    //     //    functions and blocks
    // }

    println!();
}

/// THE POLL PROTOCOL — the engine under async. A future advances via
/// `poll`:
///
///     fn poll(...) -> Poll<Self::Output>
///
///   Poll::Ready(value) — done; here's the result.
///   Poll::Pending      — not done; the executor should try again LATER,
///                        after the thing being awaited wakes it (via a
///                        WAKER registered in the Context).
///
/// The custom future below needs 3 polls. The toy executor at the bottom
/// spins on yield_now until Ready — real executors (tokio, async-std)
/// park the thread and wake it on IO events instead, but the protocol is
/// identical.
fn poll_protocol() {
    println!("== The poll protocol ==");

    let tick = Tick { polls: 0 };
    println!("  driving Tick to completion with the toy executor...");
    let polls = block_on(tick);
    println!("  Tick finished after {polls} polls");

    // Real futures await things (sockets, timers, channels) and register
    // a waker in the Context; when the awaited thing is ready, the waker
    // tells the executor to poll again. A spinning executor never parks,
    // so std's built-in no-op waker (Waker::noop) suffices — see
    // block_on below.

    println!();
}

/// CAPSTONE — Lesson 09's word-frequency counter, PARALLELIZED.
/// Threads + channels + the entry API + iterators: the message-passing
/// style ("share memory by communicating") instead of one shared map.
fn capstone_parallel_word_count() {
    println!("== Capstone: parallel word count ==");

    let text = "rust runs fast rust is safe programs in rust are fast fast rust is safe rust";

    // Lesson 09 did this with ONE loop. Now: split the words into
    // chunks, one per worker thread, and let the workers REPORT BACK:
    let words: Vec<&'static str> = text.split_whitespace().collect();
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();

    for chunk in words.chunks(4).map(|c| c.to_vec()) {
        // ^ each chunk is OWNED (a Vec) — threads need 'static data
        //   (Lesson 13), and owned chunks of 'static strs are 'static.
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            let mut counts: HashMap<&str, u32> = HashMap::new();
            for word in chunk {
                *counts.entry(word).or_insert(0) += 1; // Lesson 09's entry API
            }
            tx.send(counts).unwrap();
        }));
    }
    drop(tx); // close the channel once every worker clone is done

    // Merge the reports — rx is an iterator (Lesson 12) that ends when
    // all senders are gone:
    let mut total: HashMap<&str, u32> = HashMap::new();
    for report in rx {
        for (word, n) in report {
            *total.entry(word).or_insert(0) += n;
        }
    }
    for handle in handles {
        handle.join().expect("worker thread completed without panic");
    }

    // Rank — same deterministic tie-break as Lesson 09:
    let mut ranked: Vec<(&str, u32)> = total.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    println!(
        "  {} words -> {} workers -> {} distinct",
        words.len(),
        words.len().div_ceil(4),
        ranked.len()
    );
    for (word, count) in ranked.iter().take(3) {
        println!("  {word}: {count}");
    }
    // Exercise 8: chunks(8) — verify the RESULT doesn't change even
    // though the work is split differently.

    println!();
}

// ============================================================================
// Helpers
// ============================================================================

/// A traced async fn — you SEE when its body actually runs.
async fn traced(name: &str) -> u32 {
    println!("  {name} is running (finally!)");
    42
}

/// .await composition — an async fn awaiting other async fns:
async fn add_traced() -> u32 {
    let a = traced("first").await; // wait for the first future...
    let b = traced("second").await; // ...then the second
    a + b
}

/// A hand-written future: Pending twice, then Ready. This is the whole
/// protocol — an executor just calls poll until it says Ready.
struct Tick {
    polls: u32,
}

impl Future for Tick {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        self.polls += 1;
        if self.polls >= 3 {
            Poll::Ready(self.polls)
        } else {
            Poll::Pending // "not ready — wake me when there's something to do"
        }
    }
}

/// A TOY EXECUTOR — the smallest thing that can drive a future: poll in
/// a loop; if Pending, yield the thread and try again. Real executors
/// don't spin (they park the task and wake it on IO events via the
/// waker), but the protocol is exactly the same. ~10 lines, zero deps.
///
/// Waker::noop (std's built-in no-op waker, Rust 1.85+) is safe here
/// because a spinning executor never parks — so it never needs waking.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    let mut pinned = std::pin::pin!(future); // stack-pin the future
    loop {
        match pinned.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(), // spin — toy only!
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_future_completes_on_third_poll() {
        let polls = block_on(Tick { polls: 0 });
        assert_eq!(polls, 3);
    }
}
