# Lesson 30 — Advanced Memory Management

Covers stack vs heap layout, deterministic LIFO drop order, `Deref` & `DerefMut`, `Cell<T>` vs `RefCell<T>`, `Cow<T>`, `Weak<T>` cycle breaking, and a thread-safe `RwLock` `SharedCache`. *(Builds on Lesson 14.)*

## Concepts Covered

- **Drop order:** Local variables drop in reverse declaration order (LIFO); struct fields drop in declaration order.
- **`DerefMut` + `Cell<T>`:** Track mutable accesses via `Cell<usize>` behind `&self` with zero panic risk.
- **`Weak<T>`:** Stores non-owning back-references (`Rc::downgrade` / `.upgrade()`) to break parent-child cycles.
- **`SharedCache`:** Uses `Arc<RwLock<HashMap<String, String>>>` for concurrent readers and `Cow<'a, str>` for zero-alloc fallback values.

## Exercises

1. Add a TTL (`Instant`) per entry in `SharedCache` and evict expired entries on `get`.
2. Demonstrate `std::mem::take` and `std::mem::replace` when swapping buffers without cloning.

## Official Documentation

- [The Rust Reference — Destructors](https://doc.rust-lang.org/reference/destructors.html)
- [Rust Standard Library — `std::rc::Weak`](https://doc.rust-lang.org/std/rc/struct.Weak.html)
