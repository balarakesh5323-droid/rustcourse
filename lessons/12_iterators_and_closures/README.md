# Lesson 12 — Iterators and Closures

Lesson 08 gave closures a five-minute quickstart; Lesson 09 met iterators as
a toolkit of methods. This lesson opens both up: how closures *capture* their
environment, and the `Iterator` trait underneath every `for` loop and chain.

## Concepts covered

| Concept | Key idea |
|---|---|
| Closure | Anonymous function — `\|params\| expression`. Captures its environment instead of taking it as a parameter. |
| Capture rules | The compiler decides per variable: shared borrow (`&`), mutable borrow (`&mut`), or MOVE (ownership). Lesson 05's rules inside a closure body. |
| `move` | Forces the closure to OWN its captures — required when it outlives the scope (threads, stored callbacks). |
| Closures as values | Pass to `impl Fn(...)` parameters; return as `impl Fn(...)` — a closure's type is unnameable, so the return type must be spelled. |
| Fn / FnMut / FnOnce | The three capture styles, as traits: call many times by borrow / by mutable borrow / consuming once. The bound you write decides which closures fit. |
| Closures vs fn pointers | A captureless closure coerces to `fn(i32) -> i32`; a capturing one cannot. |
| The Iterator trait | `fn next(&mut self) -> Option<Self::Item>` — the ONLY required method. A `for` loop is next-until-`None` sugar over it. |
| Single-use | An iterator is consumed as it's drained: after the first `None`, every `next()` is `None`. |
| Custom iterators | `impl Iterator for Counter` — implement `next()`, and `map`/`filter`/`take`/`sum`/`collect`... arrive for free (default methods, Lesson 10). Every Iterator is also IntoIterator, so `for` works on it. |
| Laziness | Adapters (`map`, `filter`, `take`) only build a plan; a consumer (`collect`, `sum`, `for`) runs it. Infinite iterators are legal — `take(n)` tames them. |
| `fold` | The general aggregator: `fold(seed, \|acc, x\| ...)` — `sum`/`product`/`max` are folds in disguise. |
| `filter_map` | Map to `Option`, keep the `Some`s — parse-and-filter in one pass; `?` works inside the closure. |
| Zero cost | Iterator chains compile to the same machine code as hand-written loops (Lesson 10's monomorphization). |

## Real-world notes

- Prefer iterator pipelines over index loops: same machine code, fewer off-by-one bugs, composable.
- Reach for `move` whenever a closure must outlive the current function — threads, stored callbacks, `'static` data.
- When a function takes "any callable", pick the flavor that matches: `Fn` (read-only), `FnMut` (mutates), `FnOnce` (consumes). The standard library does exactly this — `map` is `Fn`, `sort_by` is `FnMut`, `unwrap_or_else` is `FnOnce`.
- Implement `Iterator` on your own type and `for`/`collect`/adapters all work — the cleanest way to expose a stream (ranges, parsers, sequences).
- Laziness is what makes infinite iterators safe: build endless streams, `take(n)` slices of them. The `itertools` crate is built on exactly this.

## Run it

From the repository root:

```bash
cargo run -p iterators_and_closures
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Move probe.** In `closures_capture()`, uncomment the `payload` print
   after the `move` closure and read the "value moved" compile error. Then
   delete the `move` keyword and re-run: without it the closure only
   BORROWS `payload` — explain in a comment why that's fine here.
2. **Capturing vs captureless.** In `closures_as_values()`, uncomment the
   `capturing` fn-pointer probe and read the error: captureless closures
   coerce to `fn` pointers; capturing ones can't.
3. **The right bound.** In `the_three_flavors()`, uncomment
   `call_twice(|| hits += 1);` and read why a `FnMut` closure doesn't fit
   an `F: Fn` bound. Fix it by changing `call_twice`'s bound to `FnMut`
   (and its parameter to `mut f: F`) — then re-run. Also uncomment the
   second `consume();` probe and read the moved-value error.
4. **Moved, for real.** In `the_iterator_trait()`, uncomment the
   `consumed` print after `into_iter()` and read the "value moved" error.
5. **Fibonacci iterator.** In `your_own_iterator()`, add
   `struct Fibo { current: u64, next: u64 }` with `new()` and
   `impl Iterator` (Item = `u64`) producing 1, 1, 2, 3, 5, 8...
   (hint: each step, `current` and `next` swap, and `next` becomes
   `current + next`). Print the first 10 with `.take(10)`, then loop over
   `Fibo::new()` directly in a `for`.
6. **The infinite hang.** In `laziness()`, uncomment the `collect` on the
   infinite pipeline and watch it hang — Ctrl+C to escape, then comment it
   back. Laziness built the chain safely; consuming an endless stream is
   what bites.
7. **Hottest sensor.** Extend the capstone: print the sensor with the
   highest value using `max_by_key(|r| r.value)`, and compute the average
   of only the "hot" readings (>= threshold) with `filter` + `fold`.

## What's next

Lesson 13: lifetimes — references and the grammar of "how long" (promised in
Lesson 08).
