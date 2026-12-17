# Lesson 31 — Advanced Lifetimes and Borrowing

Covers multiple lifetime parameters (`'src`, `'cfg`), outlives bounds (`'long: 'short`), generic bounds (`T: 'a`), variance, higher-ranked trait bounds (`for<'a>`), and async lifetime constraints. *(Builds on Lesson 13.)*

## Concepts Covered

- **Decoupled lifetimes (`'src`, `'cfg`):** Prevent a short-lived config borrow from over-constraining slices parsed from a longer-lived input buffer.
- **Outlives bounds (`'long: 'short`):** Allows returning `&'long str` where `&'short str` is expected (covariance).
- **HRTBs (`for<'a>`):** Required when a closure/callback borrows temporary items generated inside the callee.
- **Async lifetime note:** `tokio::spawn` requires `'static` futures—either move owned data (`String`, `Arc<T>`) into `async move` or use local `.await` / `tokio::join!` when borrowing.

## Exercises

1. Extend `BorrowedParser` to yield an `Iterator<Item = Record<'src>>` without allocating a `Vec`.
2. Add a lifetime-parameterized `HeaderLine<'a>` parser for HTTP `"Name: Value"` lines.

## Official Documentation

- [Rustonomicon — Subtyping and Variance](https://doc.rust-lang.org/nomicon/subtyping.html)
- [The Rust Reference — Trait and Lifetime Bounds](https://doc.rust-lang.org/reference/trait-bounds.html)
