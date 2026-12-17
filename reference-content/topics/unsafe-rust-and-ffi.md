---
id: unsafe-rust-and-ffi
title: Unsafe Rust, Raw Pointers, FFI & Safe Abstractions
shortDescription: "The 5 `unsafe` superpowers, raw pointers (`*const T`/`*mut T`), Edition 2024 `unsafe` rules, `unsafe trait`, FFI, and `// SAFETY:` invariants."
category: advanced-rust
difficulty: advanced
tags:
  - unsafe
  - raw-pointers
  - ffi
  - MaybeUninit
  - safety
aliases:
  - unsafe blocks
  - raw pointers
  - C FFI
prerequisites:
  - ownership-and-borrowing
  - advanced-memory-cow-weak-and-drop-order
related:
  - advanced-concurrency-atomics-and-threadpool
projects:
  - 34_unsafe_rust
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Unsafe Rust
    url: https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html
  - title: The Rustonomicon
    url: https://doc.rust-lang.org/nomicon/
---

## 1. What Is It?

**Quick Explanation:** `unsafe` tells the Rust compiler that *you* are manually upholding invariants it cannot prove automatically: dereferencing raw pointers (`*const T`, `*mut T`), calling `unsafe fn` / `unsafe extern "C"`, accessing `static mut`, implementing `unsafe trait`, and reading `union` fields.

**Deep Dive:** `unsafe` does **not** disable the borrow checker for `&T` and `&mut T`! Instead, it isolates low-level operations inside small audited blocks wrapped by 100% safe public APIs (`FixedRing<T>`, `split_at_mut_safe`). In Rust Edition 2024, even inside an `unsafe fn`, unsafe operations require an explicit `unsafe { ... }` block, and FFI items use `unsafe extern "C"` and `#[unsafe(no_mangle)]`.

## 2. Why Does Rust Provide It?

OS syscalls, C FFI, lock-free structures, and split mutable slices require primitives that static borrow checking alone cannot express—encapsulating them keeps 99% of application code safe.

## 3. When Should I Use It?

- Wrapping C FFI libraries, hardware registers, or verified performance-critical buffers (`MaybeUninit<T>`, disjoint `from_raw_parts_mut`) behind safe Rust types.

## 4. When Should I Avoid It?

- Never use `unsafe` to "work around" borrow checker errors in normal application code (`Vec`, `HashMap`, `Arc`, `Mutex`, or indices work safely).

## 5. Basic Syntax

```rust
// SAFETY: `mid <= len` guarantees both slices are in-bounds and non-overlapping.
unsafe {
    (
        std::slice::from_raw_parts_mut(ptr, mid),
        std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
    )
}
```

## 6. Detailed Syntax

- **Edition 2024 FFI:** `#[unsafe(no_mangle)] pub extern "C" fn add(a: i32, b: i32) -> i32` and `unsafe extern "C" { safe fn abs(x: i32) -> i32; }`.
- **Unsafe traits:** `pub unsafe trait ZeroSafe: Copy {}` shifts invariant proof onto `unsafe impl ZeroSafe for u64 {}`.

## 7. Practical Examples

### [Repository Excerpt] `FixedRing<T>` Safe Wrapper over `MaybeUninit<T>` (`lessons/34_unsafe_rust/src/lib.rs#L65-L84`)

```rust
pub fn pop(&mut self) -> Option<T> {
    if self.len == 0 {
        return None;
    }
    let idx = self.head;
    self.head = (self.head + 1) % self.capacity();
    self.len -= 1;
    // SAFETY:
    // Slot `idx` was initialized by `MaybeUninit::write` when `len` was incremented,
    // and advancing `head` + decrementing `len` transfers ownership once without double-read.
    Some(unsafe { self.buf[idx].assume_init_read() })
}
```

## 8. Line-by-Line Explanation

1. `self.head = (self.head + 1) % ...; self.len -= 1;` — Updates tracking indices *before* `assume_init_read()`, ensuring Drop cannot double-free that slot even if a panic occurs later.
2. `// SAFETY: ...` — Documents the exact proof why the slot is initialized and unaliased.

## 9. Common Mistakes

- **Creating aliased `&mut T` references via raw pointers:** Two `&mut` pointers to overlapping memory is immediate Undefined Behavior (even if never written to).
- **Forgetting `Drop` on `MaybeUninit<T>`:** `MaybeUninit<T>` never automatically drops initialized elements; `impl Drop for FixedRing<T>` must drain them.

## 10. Compiler Errors and Solutions

- **`E0133: dereference of raw pointer is unsafe`**: Wrap in a minimal `unsafe { ... }` block with a `// SAFETY:` comment after verifying alignment, non-nullness, and lifetime bounds.

## 11. Best Practices

- Require `// SAFETY:` comments on every `unsafe` block and `# Safety` doc sections on every `unsafe fn` / `unsafe trait`.
- Test unsafe data structures with `Drop` counters and `cargo miri test` when available.

## 12. Performance Considerations

- `MaybeUninit<T>` avoids zero-initializing unpopulated buffer slots while keeping array indexing fast.

## 13. Security Considerations

- Memory corruption and out-of-bounds reads/writes in `unsafe` reintroduce C-class CVEs (buffer overflows, UAF). Keep `unsafe` surface tiny and audit every boundary check (`if mid > len { return None; }`).

## 14. Production-Quality Usage

- **Beginner-friendly:** Avoid `unsafe` altogether and use `slice.split_at_mut(mid)` / `VecDeque`.
- **Idiomatic:** Use safe standard abstractions first; audit with `clippy::undocumented_unsafe_blocks`.
- **Production-ready:** Minimal encapsulated `unsafe` modules, explicit `# Safety` & `// SAFETY:` proofs, `Drop` leak tests, and Miri/ASAN CI checks.

## 15. Related Topics

- [Advanced Memory — Drop Order, DerefMut, Cow & Weak](/topics/advanced-memory-cow-weak-and-drop-order)
- [Advanced Concurrency — Send/Sync, Atomics & Thread Pools](/topics/advanced-concurrency-atomics-and-threadpool)

## 16. Official Rust Documentation

- [The Rust Book — Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
