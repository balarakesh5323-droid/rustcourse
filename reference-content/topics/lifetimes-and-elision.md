---
id: lifetimes-and-elision
title: Lifetimes, Elision Rules & 'static
shortDescription: "Explicit `'a` annotations, the three lifetime elision rules, structs holding references, anonymous `'_`, and `'static` vs `T: 'static`."
category: ownership-and-memory
difficulty: intermediate
tags:
  - lifetimes
  - elision
  - static
  - zero-copy
  - references
aliases:
  - Lifetime annotations
  - "'static"
  - Excerpt<'a>
prerequisites:
  - ownership-and-borrowing
  - structs-and-methods
related:
  - smart-pointers-box-rc-refcell
  - async-concurrency-and-arc-mutex
projects:
  - 13_lifetimes
  - 31_advanced_lifetimes
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Validating References with Lifetimes
    url: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
  - title: Rustonomicon - Lifetimes
    url: https://doc.rust-lang.org/nomicon/lifetimes.html
---

## 1. What Is It?

**Quick Explanation:** A lifetime (`'a`) is a compile-time generic label linking the validity of a returned or stored reference to the input references it borrows from. Rust infers most lifetimes via three elision rules; explicit `'a` is needed only when ambiguity exists (e.g., two input references) or on structs storing references (`struct Pair<'a>`).

**Deep Dive:** Lifetimes never extend or shorten how long values live at runtime—they let the compiler verify at compile time that no reference outlives its target. Understanding the difference between `&'static str` (reference valid for the whole program) and `T: 'static` (a type containing *no* short-lived borrows—which owned `String` and `Vec` satisfy!) is essential for `thread::spawn` and `tokio::spawn`.

## 2. Why Does Rust Provide It?

Zero-copy parsing and reference-returning functions (`fn first_word(s: &str) -> &str`) would be memory-unsafe without a compile-time proof that outputs cannot outlive inputs.

## 3. When Should I Use It?

- **Multiple reference inputs returning a reference:** `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`.
- **Zero-copy views/parsers:** `struct Pair<'a> { key: &'a str, value: &'a str }` parsed directly from an input buffer.
- **`'_` anonymous lifetime:** `fn parse_pairs(input: &str) -> Vec<Pair<'_>>`.

## 4. When Should I Avoid It?

- Avoid putting `'a` on domain entities (`User`, `Post`, `Task`) stored in databases or `AppState`—own `String`s there so structs are `Send + 'static` and easy to move across async boundaries.
- Don't force `'a` onto functions where elision already works.

## 5. Basic Syntax

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

struct Excerpt<'a> {
    part: &'a str,
}
```

## 6. Detailed Syntax

- **Three Elision Rules:**
  1. Each elided input reference gets a distinct lifetime parameter.
  2. If there is exactly one input lifetime, it applies to all elided output lifetimes (`fn first_word(s: &str) -> &str`).
  3. If `&self` or `&mut self` is a parameter, `self`'s lifetime applies to all elided output lifetimes.
- **`T: 'static` bound:** Requires `T` to hold no non-`'static` borrows. Owned types (`String`, `Arc<AppState>`) satisfy `T: 'static`!

## 7. Practical Examples

### [Repository Excerpt] Zero-Copy `Pair<'_>` Parser & `Excerpt<'a>` (`lessons/13_lifetimes/src/main.rs#L197-L266`)

```rust
struct Excerpt<'a> {
    part: &'a str,
    whole: &'a str,
}

#[derive(Debug)]
struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

fn parse_pairs(input: &str) -> Vec<Pair<'_>> {
    input
        .split(' ')
        .filter_map(|token| {
            let mut kv = token.split('=');
            let key = kv.next()?;
            let value = kv.next()?;
            Some(Pair { key, value })
        })
        .collect()
}
```

## 8. Line-by-Line Explanation

1. `struct Pair<'a>` — Declares that `Pair` cannot outlive the string slice `'a` from which `key` and `value` were borrowed.
2. `-> Vec<Pair<'_>>` — Uses the anonymous lifetime `'_` to connect every `Pair` inside the `Vec` to `input: &str` without naming `'a`.

## 9. Common Mistakes

- **Direct byte-range slicing (`13_lifetimes/src/main.rs:205`):** `&whole[start..end]` panics if `start`/`end` are out of bounds or fall mid-UTF-8 character; prefer `whole.get(start..end)`.
- **Misreading `T: 'static`:** Thinking `tokio::spawn` needs `&'static str` everywhere—passing an owned `String` satisfies `T: 'static`.
- **Over-constraining with one `'a`:** Using `'a` on a configuration needle parameter that isn't returned forces unnecessary lifetime coupling.

## 10. Compiler Errors and Solutions

- **`E0106: missing lifetime specifier`**: Add `'a` to relate output references to the input they borrow from—or return an owned `String` if the value is newly created inside the function.
- **`E0597: borrowed value does not live long enough`**: Ensure the owner outlives any `Excerpt<'a>` or reference borrowing from it.

## 11. Best Practices

- Keep domain models owned (`String`) and reserve `'a` structs for short-lived parsers, iterators, and view projections.
- Use `'_` in `impl fmt::Display` (`fmt::Formatter<'_>`) and return types like `Vec<Pair<'_>>`.

## 12. Performance Considerations

- Zero-copy parsing (`parse_pairs` returning `Vec<Pair<'_>>`) performs zero `String` allocations per token.

## 13. Security Considerations

- Guard byte-slice boundaries with `.get(start..end)` on untrusted indices to prevent panics.

## 14. Production-Quality Usage

- **Beginner-friendly:** Cloning `String` everywhere to avoid `'a`.
- **Idiomatic:** Borrowing `&str` / `&[T]` in functions and using `'_` for zero-copy views (`Pair<'_>`).
- **Production-ready:** Owned `Send + 'static` models for async state + zero-copy `Pair<'_>` / `.get(start..end)` parsers on hot ingestion paths.

## 15. Related Topics

- [Ownership & Borrowing](/topics/ownership-and-borrowing)
- [Async, Concurrency & Arc<Mutex<T>>](/topics/async-concurrency-and-arc-mutex)

## 16. Official Rust Documentation

- [The Rust Book — Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Common Rust Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)
