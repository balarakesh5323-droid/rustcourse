// ============================================================================
// Lesson 12 — Iterators and Closures
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p iterators_and_closures
//
// Lesson 08 gave closures a five-minute quickstart; Lesson 09 met iterators
// as a toolkit of methods. This lesson opens BOTH up:
//
//   - Closures: how they CAPTURE their environment (borrow vs move), how to
//     pass and return them, and the three flavors — Fn, FnMut, FnOnce
//   - The Iterator trait itself: next(), why `for` is sugar over it, and
//     how to build your OWN iterator (inheriting the whole toolkit)
//   - Laziness: chains do nothing until a consumer runs them
//   - Zero cost: iterator pipelines compile down to plain loops
//   - Capstone: a tiny metrics pipeline — parse, filter, aggregate
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

fn main() {
    closures_capture();
    closures_as_values();
    the_three_flavors();
    the_iterator_trait();
    your_own_iterator();
    laziness();
    capstone_pipeline();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// CLOSURE CAPTURE — a closure is a function that REMEMBERS its environment.
///
/// The compiler decides, per captured variable, how it enters the closure:
/// by shared borrow, by mutable borrow, or by MOVE. Lesson 05's ownership
/// rules, now applied inside a closure body.
fn closures_capture() {
    println!("== Closures: how they capture variables ==");

    // 1. SHARED BORROW — reading a captured value:
    let name = String::from("rust");
    let greet = || println!("hello, {name}!"); // captures `name` by &
    greet();
    greet(); // callable any number of times...
    println!("name still here after calling: {name}"); // ...untouched

    // 2. MUTABLE BORROW — changing a captured value:
    let mut hits = 0;
    let mut miss = || {
        hits += 1; // captures `hits` by &mut
        println!("miss #{hits}");
    };
    miss();
    miss();
    println!("hits after two misses: {hits}");

    // 3. MOVE — the closure takes OWNERSHIP of what it captures:
    let payload = vec![1, 2, 3];
    let consume = move || println!("payload: {payload:?}");
    // `payload` MOVED into `consume` — it's gone from this scope:
    // println!("{payload:?}"); // compile error: use of moved value (exercise 1)
    consume();

    println!();
}

/// CLOSURES AS VALUES — pass them to functions, return them from functions.
fn closures_as_values() {
    println!("== Closures as values ==");

    // Pass to a function — the `impl Fn` bound accepts ANY callable:
    let double = |x: i32| x * 2;
    println!("apply(double, 21)  = {}", apply(double, 21));

    // ...and the closure can CAPTURE — that's what makes this useful:
    let factor = 3;
    let triple = |x: i32| x * factor; // captures `factor` by shared borrow
    println!("apply(triple, 7)   = {}", apply(triple, 7));

    // Return a closure from a function — the return type MUST be spelled:
    // `impl Fn(...)` (a closure's type is unnameable).
    let add_ten = make_adder(10);
    println!("make_adder(10)(5)  = {}", add_ten(5));

    // A closure with NO captures can become a plain fn pointer:
    let captureless: fn(i32) -> i32 = |x| x * x;
    println!("captureless coerced to fn pointer: {}", captureless(6));
    // A CLOSURE THAT CAPTURES cannot — uncomment and read (exercise 2):
    // let factor = 3;
    // let capturing: fn(i32) -> i32 = |x| x * factor;
    // -> error: expected function pointer, found closure

    println!();
}

/// Only accepts `Fn` closures — callable any number of times, no mutation.
fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

/// Only accepts `FnOnce` closures — consumed on the single call.
fn call_once<F: FnOnce()>(f: F) {
    f();
}

/// THE THREE FLAVORS — Fn, FnMut, FnOnce: how a closure uses its captures.
///
/// Every closure implements one to three of these traits (Lesson 10!):
///   Fn      — borrows captures;  callable many times
///   FnMut   — mutably borrows;   callable many times, mutates
///   FnOnce  — CONSUMES captures; callable exactly once
/// The bound you write on a parameter decides which closures fit.
fn the_three_flavors() {
    println!("== Fn, FnMut, FnOnce ==");

    // FnMut in action — mutable state across calls:
    let mut hits = 0;
    let mut counter = || {
        hits += 1;
        hits
    };
    println!("first call:  {}", counter()); // &mut capture -> FnMut
    println!("second call: {}", counter());
    println!("hits after two calls: {hits}");

    // Fn in action — no captures, callable any number of times:
    print!("call_twice: ");
    call_twice(|| print!("hi "));
    println!();

    // FnOnce in action — the closure consumes what it captured:
    let data = vec![4, 5, 6];
    let consume = move || println!("data: {data:?} (gone afterward)");
    call_once(consume); // `consume` MOVED into the function — one shot only
    // consume(); // compile error: use of moved value `consume` (exercise 3)

    // An Fn-only bound REJECTS a mutating closure — uncomment and read
    // (exercise 3):
    // call_twice(|| hits += 1);
    // -> error: `|| hits += 1` implements FnMut, not Fn

    println!();
}

/// THE ITERATOR TRAIT — the engine under every `for` loop and chain.
///
///     trait Iterator {
///         type Item;
///         fn next(&mut self) -> Option<Self::Item>;
///     }
///
/// One method. `next()` hands back `Some(value)` per step and `None` when
/// done. `for x in collection` IS this loop, sugared. Everything else
/// (`map`, `filter`, `collect`...) is a default method built on `next()`.
fn the_iterator_trait() {
    println!("== The Iterator trait ==");

    // 1. DRIVE IT BY HAND — the raw form `for` hides. (The `allow` is
    //    deliberate: clippy's "just use a for loop" is exactly what this
    //    section is about.)
    let trio = vec![10, 20, 30];
    let mut it = trio.iter();
    #[allow(clippy::while_let_on_iterator)]
    while let Some(n) = it.next() {
        print!("{n} ");
    }
    println!("<- one next() per step");

    // Iterators are SINGLE-USE: once drained, next() returns None forever:
    println!("drained? next() -> {:?}", it.next());

    // 2. `for` IS THAT LOOP, SUGARED — and the collection form decides
    //    borrow vs move (Lesson 09's three forms):

    // Borrow: `&trio` -> Item = &i32. The Vec survives the loop:
    for n in &trio {
        print!("read {n} ");
    }
    println!();

    // Consume: the Vec MOVES into the loop and is gone afterward:
    let consumed = vec![4, 5, 6];
    let sum: i32 = consumed.into_iter().sum();
    // println!("{consumed:?}"); // compile error: use of moved value (exercise 4)
    println!("consumed into sum: {sum}");

    println!();
}

/// A counting iterator: yields 1, 2, 3, ... up to `max`, then None.
///
/// The point of this struct: implement `next()` ONCE and the entire adapter
/// family (`map`, `filter`, `take`, `sum`, `collect`...) arrives for FREE —
/// they're default methods on the trait (Lesson 10's default methods, at
/// work).
struct Counter {
    current: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Counter {
        Counter { current: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        if self.current <= self.max {
            Some(self.current)
        } else {
            None // signal: done. The loop/adapter machinery stops here.
        }
    }
}

fn your_own_iterator() {
    println!("== Your own iterator: Counter ==");

    // The raw form — next() by hand:
    let mut counter = Counter::new(3);
    println!("next(): {:?}", counter.next()); // Some(1)
    println!("next(): {:?}", counter.next()); // Some(2)
    println!("next(): {:?}", counter.next()); // Some(3)
    println!("next(): {:?}", counter.next()); // None — done

    // The whole toolkit, FREE:
    let evens: Vec<u32> = Counter::new(20).filter(|n| *n % 2 == 0).collect();
    println!("evens 1..=20:  {evens:?}");

    let total: u32 = Counter::new(5).map(|n| n * n).sum();
    println!("sum of squares 1..=5: {total} (1 + 4 + 9 + 16 + 25)");

    // `for` works on it directly — every Iterator is also IntoIterator:
    print!("for over Counter::new(5): ");
    for n in Counter::new(5) {
        print!("{n} ");
    }
    println!();

    // Exercise 5: build a Fibonacci iterator here — `struct Fibo`.

    println!();
}

/// LAZINESS — iterator adapters do NOTHING until a consumer runs.
///
/// `map`/`filter`/`take` only build a DESCRIPTION of the work. The chain
/// runs when a CONSUMER (`collect`, `sum`, `count`, `for`...) asks for
/// values. That's why chains are free until used — and why INFINITE
/// iterators are legal: `take(3)` on an endless stream is fine; `collect`
/// on one is not.
fn laziness() {
    println!("== Laziness ==");

    // An INFINITE iterator is legal — `0..` never ends:
    let numbers = 0..;

    // Adapters only DESCRIBE work. Build the chain — nothing runs:
    let pipeline = numbers.map(|n| {
        println!("  (computing {n} * 2)"); // never runs yet
        n * 2
    });
    println!("chain built — no '(computing ...)' lines yet");

    // A CONSUMER runs it. take(3) bounds the infinite stream:
    let first_three: Vec<i32> = pipeline.take(3).collect();
    println!("take(3) -> {first_three:?}");
    // ^ exactly three '(computing ...)' lines fired — laziness at work.

    // Without take, collect on an infinite iterator HANGS (exercise 6):
    // let everything: Vec<i32> = pipeline.collect(); // HANG — Ctrl+C to escape

    println!();
}

/// One parsed telemetry reading — the capstone's data type.
#[derive(Debug)]
struct Reading {
    sensor: &'static str,
    value: i32,
}

/// The first reading matching `pick` — a predicate closure as a parameter.
/// The bound accepts ANY callable shaped `(&Reading) -> bool` (Lesson 10's
/// trait bounds, in daily use).
fn first_matching(readings: &[Reading], pick: impl Fn(&Reading) -> bool) -> Option<&Reading> {
    readings.iter().find(|r| pick(r))
}

/// CAPSTONE — a tiny metrics pipeline: parse, filter, aggregate.
/// Closures, iterators, and a custom flavor, all in one flow.
fn capstone_pipeline() {
    println!("== Capstone: a metrics pipeline ==");

    // Raw telemetry: key=value pairs in one string.
    let raw = "cpu=72 mem=64 cpu=91 disk=35 cpu=58 mem=77";

    // 1. PARSE — split, keep only well-formed pairs. filter_map maps to
    //    Option and keeps the Some's; `?` inside the closure bails out on
    //    a bad pair (Lessons 07/08 callbacks, doing real work):
    let readings: Vec<Reading> = raw
        .split(' ')
        .filter_map(|pair| {
            let mut kv = pair.split('=');
            let sensor = kv.next()?;
            let value = kv.next()?.parse().ok()?;
            Some(Reading { sensor, value })
        })
        .collect();
    println!("parsed {} readings: {readings:?}", readings.len());

    // 2. FILTER — the threshold is just a captured variable; no plumbing:
    let threshold = 70;
    print!("hot (>= {threshold}): ");
    for r in readings.iter().filter(|r| r.value >= threshold) {
        print!("{}={} ", r.sensor, r.value);
    }
    println!();

    // 3. AGGREGATE — fold: an accumulator + a closure, one pass:
    let total: i32 = readings.iter().fold(0, |acc, r| acc + r.value);
    let average = total as f64 / readings.len() as f64;
    println!("fold -> total {total}, average {average:.1}");

    // 4. GENERIC HELPERS — pass a predicate as a closure:
    match first_matching(&readings, |r| r.value > 80) {
        Some(r) => println!("first_matching(> 80): {} = {}", r.sensor, r.value),
        None => println!("first_matching(> 80): none"),
    }
    // Exercise 7: extend the capstone — hottest sensor, hot-only average.

    println!();
}

/// Helper for `closures_as_values` — the `impl Fn` bound accepts any
/// callable shaped `fn(i32) -> i32`.
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

/// Helper for `closures_as_values` — returns a closure. The return type
/// MUST be spelled `impl Fn(...)`: a closure's concrete type is unnameable.
/// `move` because `n` must outlive this function.
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}
