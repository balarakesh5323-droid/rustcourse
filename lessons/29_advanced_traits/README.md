# Lesson 29 — Advanced Traits and Type System

Associated types, supertraits, blanket implementations, orphan rule newtypes, `TryFrom`/`TryInto`, `AsRef`/`Borrow`/`ToOwned`, dynamic dispatch (`dyn Trait`), and higher-ranked trait bounds (`for<'a>`). *(Builds on Lesson 10.)*

## Concepts Covered

- **Associated types vs generic traits:** One `type Input; type Output;` per `(Trait, Impl)` pair.
- **Supertraits:** `trait PrioritizedPlugin: Plugin` guarantees every `PrioritizedPlugin` also implements `Plugin` and `fmt::Debug`.
- **Blanket implementations & orphan rules:** `impl<T: fmt::Display> AuditTag for T`; wrap external types (`TagList(Vec<String>)`) to satisfy coherence.
- **Fallible conversions:** `TryFrom<u16>` + auto-derived `TryInto`.
- **HRTBs (`for<'a>`):** `F: for<'a> Fn(&'a str) -> bool` lets a generic function call `F` with short local borrows.

## Exercises

1. Implement `DataAdapter` for a CSV-row parser (`type Input = &'a str` or `String`, `type Output = Vec<String>`).
2. Add a `RejectEmptyPlugin` that returns `Err(AdapterError(...))` when input is blank.

## Official Documentation

- [The Rust Book — Advanced Traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
- [Rustonomicon — Higher-Rank Trait Bounds](https://doc.rust-lang.org/nomicon/hrtb.html)
