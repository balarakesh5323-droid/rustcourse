# Lesson 34 — Unsafe Rust

Explains what `unsafe` actually enables (the 5 superpowers), raw pointers (`*const T`, `*mut T`), Edition 2024 `unsafe` requirements, `unsafe trait`, FFI basics, undefined behavior, and encapsulating `unsafe` inside safe abstractions with `// SAFETY:` proofs.

## The Five Unsafe Superpowers

1. Dereference raw pointers (`*const T`, `*mut T`).
2. Call `unsafe fn` or `unsafe extern "C"` functions.
3. Access or modify mutable static variables.
4. Implement an `unsafe trait` (`Send`, `Sync`, `ZeroSafe`).
5. Access fields of a `union`.

> **Important:** `unsafe` does **not** turn off the borrow checker for `&T` / `&mut T` references!

## Good Practices vs Bad Practices

- **Good:** Minimize `unsafe` blocks, document every safety precondition with `// SAFETY: ...`, test Drop/ownership edge cases, and expose 100% safe public APIs (`FixedRing`, `split_at_mut_safe`).
- **Bad:** Sprinkling `unsafe` to bypass borrow checker complaints or dereferencing unaligned/dangling pointers without proving provenance and initialization.

## Exercises

1. Add a `peek(&self) -> Option<&T>` method to `FixedRing<T>` with a documented `// SAFETY:` comment.
2. Run `cargo test -p unsafe_rust` (and optionally `cargo miri test -p unsafe_rust` if Miri is installed).

## Official Documentation

- [The Rust Book — Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
