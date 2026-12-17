---
id: closures-and-iterators
title: Closures & Lazy Iterators
shortDescription: Capture modes (`&`, `&mut`, `move`), `Fn`/`FnMut`/`FnOnce`, `impl Fn`, custom `Iterator` implementations, and zero-cost lazy pipelines.
category: advanced-rust
difficulty: intermediate
tags:
  - closures
  - iterators
  - Fn
  - FnMut
  - FnOnce
  - filter_map
aliases:
  - iter vs iter_mut vs into_iter
  - custom iterator
  - iterator adaptors
prerequisites:
  - collections-vec-string-hashmap
  - traits-and-generics
related:
  - lifetimes-and-elision
  - async-concurrency-and-arc-mutex
projects:
  - 12_iterators_and_closures
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Iterators and Closures
    url: https://doc.rust-lang.org/book/ch13-00-functional-features.html
  - title: std::iter::Iterator
    url: https://doc.rust-lang.org/std/iter/trait.Iterator.html
---

## 1. What Is It?

**Quick Explanation:** Closures are anonymous functions (`|x| x + n`) that capture surrounding variables by `&`, `&mut`, or `move`, implementing `FnOnce`, `FnMut`, or `Fn`. Iterators (`trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }`) build lazy data pipelines consumed by `.collect()`, `.sum()`, `.fold()`, or `for`.

**Deep Dive:** Rust compiles each closure to an anonymous struct holding its captured bindings, and each iterator adaptor (`map`, `filter`, `filter_map`, `take`) to a lazy wrapper struct. Nothing executes until a consumer pulls elements via `next()`, and LLVM fuses the chain into tight loops with zero intermediate `Vec` allocations.

## 2. Why Does Rust Provide It?

Combinator pipelines replace error-prone index loops and temporary intermediate vectors with readable, composable, bounds-check-free machine code.

## 3. When Should I Use It?

- **`filter_map`, `map`, `filter`, `fold`:** Parsing, transforming, filtering, and aggregating streams or slices.
- **`move` closures:** Returning closures (`-> impl Fn(...)`), `Rc<RefCell<T>>` callbacks, `thread::spawn`, and `tokio::spawn`.
- **Custom `impl Iterator`:** Paginated APIs, stateful generators, custom cursors.

## 4. When Should I Avoid It?

- Avoid giant 10-stage chained `.collect()` pipelines when a plain `for` loop with early `return ?` error handling is clearer (especially with `Result` inside async loops).
- Never mutate shared state via side effects inside `.map(...)` without consuming—lazy iterators won't run at all!

## 5. Basic Syntax

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

let sum: i32 = (1..=10)
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .sum();
```

## 6. Detailed Syntax

- **Trait hierarchy:** `Fn: FnMut: FnOnce`. Accept `FnOnce` for one-shot callbacks, `FnMut` for stateful accumulators, `Fn` for shared/reusable callbacks.
- **Three iteration flavors:** `.iter()` (`&T`), `.iter_mut()` (`&mut T`), `.into_iter()` (`T`).

## 7. Practical Examples

### [Repository Excerpt] Custom `Iterator` & `filter_map` Parser (`lessons/12_iterators_and_closures/src/main.rs#L212-L223, L310-L318`)

```rust
impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.current += 1;
        if self.current <= self.max {
            Some(self.current)
        } else {
            None
        }
    }
}

let readings: Vec<Reading> = raw
    .split(' ')
    .filter_map(|pair| {
        let mut kv = pair.split('=');
        let sensor = kv.next()?;
        let value = kv.next()?.parse().ok()?;
        Some(Reading { sensor, value })
    })
    .collect();
```

## 8. Line-by-Line Explanation

1. `impl Iterator for Counter` — Implementing just `type Item` and `next()` automatically unlocks 70+ default methods (`map`, `take`, `zip`, `sum`) and `for` loop support via blanket `IntoIterator`.
2. `pair.split('=')` + `?` — Returns `None` inside the `filter_map` closure on malformed tokens, skipping bad entries without crashing.

## 9. Common Mistakes

- **Fused/overflowing custom iterators (`12_iterators_and_closures/src/main.rs:216`):** Incrementing `self.current += 1` unconditionally before checking `<= self.max` overflows if `max == u32::MAX` or `next()` is polled billions of times after `None`; check `if self.current < self.max` first.
- **Unchecked division (`src/main.rs:331`):** `sum / readings.len() as f64` produces `NaN` if `readings` is empty.
- **Using `split('=')` instead of `split_once('=')`:** `split('=')` ignores trailing `=` parts instead of treating `"a=1=2"` cleanly.

## 10. Compiler Errors and Solutions

- **`E0525: expected a closure that implements Fn, but this closure only implements FnMut`**: The closure mutates captured state; change the bound from `F: Fn` to `F: FnMut` (or use `Cell`/`Mutex` if `Fn` is required).
- **`E0282: type annotations needed` on `.collect()`**: Annotate `let out: Vec<_> = ...collect();` or use `.collect::<Vec<_>>()`.

## 11. Best Practices

- Prefer `for` loops for side effects and `.iter()` chains for transformations.
- Use `split_once('=')` for `key=value` parsing (as Lesson 24 does in `grants()`).
- Implement `std::iter::FusedIterator` (or guard `next()`) so custom iterators always keep returning `None` after exhaustion.

## 12. Performance Considerations

- Iterators avoid intermediate `Vec` allocations and let the compiler eliminate bounds checks.
- `.collect::<Result<Vec<_>, _>>()` short-circuits on the first `Err`, avoiding wasted work.

## 13. Security Considerations

- Always bound `.take(max)` when consuming potentially infinite iterators (`0..`, `repeat`) or external streams.

## 14. Production-Quality Usage

- **Beginner-friendly:** Building 3 temporary `Vec`s in separate `for` loops.
- **Idiomatic:** Single `filter_map` / `map` / `collect` pipeline with zero intermediate vectors.
- **Production-ready:** `split_once('=')` strict parsing, empty-slice guards before division, and `.collect::<Result<Vec<_>, ParseError>>()` when malformed inputs should fail loudly.

## 15. Related Topics

- [Traits & Generics](/topics/traits-and-generics)
- [Collections: Vec, String & HashMap](/topics/collections-vec-string-hashmap)

## 16. Official Rust Documentation

- [The Rust Book — Processing a Series of Items with Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [Rust Standard Library — `Iterator`](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
