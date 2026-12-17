---
id: smart-pointers-box-rc-refcell
title: Smart Pointers — Box<T>, Rc<T>, RefCell<T>, Deref & Drop
shortDescription: Heap indirection (`Box`), single-thread reference counting (`Rc`), interior mutability (`Cell`/`RefCell`), `Deref` coercion, and `Drop` RAII.
category: advanced-rust
difficulty: intermediate
tags:
  - smart-pointers
  - Box
  - Rc
  - RefCell
  - Cell
  - Deref
  - Drop
aliases:
  - Deref coercion
  - interior mutability
  - Box vs Rc vs Arc
prerequisites:
  - ownership-and-borrowing
  - traits-and-generics
related:
  - async-concurrency-and-arc-mutex
  - lifetimes-and-elision
projects:
  - 14_smart_pointers
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Smart Pointers
    url: https://doc.rust-lang.org/book/ch15-00-smart-pointers.html
  - title: std::cell::RefCell
    url: https://doc.rust-lang.org/std/cell/struct.RefCell.html
---

## 1. What Is It?

**Quick Explanation:** Smart pointers are structs implementing `Deref` (acting like references) and `Drop` (cleaning up resources automatically). `Box<T>` owns a single heap allocation; `Rc<T>` shares ownership on one thread; `RefCell<T>` and `Cell<T>` allow interior mutability through `&self` by checking borrows at runtime (or copying).

**Deep Dive:** `Deref` coercion lets `&Box<String>` automatically pass to functions expecting `&str`. `Drop` executes deterministic RAII cleanup in reverse declaration order—powering `Box` deallocation, `RefMut` borrow release, `MutexGuard` unlocking, and `sqlx::Transaction` auto-rollback.

## 2. Why Does Rust Provide It?

Recursive types (`enum List { Cons(i32, Box<List>), Nil }`) need known pointer size, and graphs/closures sometimes require shared single-thread ownership (`Rc`) or runtime-checked mutation (`RefCell`) where static scopes cannot express the borrowing pattern.

## 3. When Should I Use It?

- **`Box<T>`:** Recursive data structures, large structs moved cheaply, `Box<dyn Trait>`.
- **`Rc<T>` / `Rc<RefCell<T>>`:** Single-threaded shared state, GUI trees, multiple local closures sharing a counter.
- **`Cell<T>`:** Zero-panic interior mutability for small `Copy` counters/flags.
- **`Deref` / `Drop`:** Custom smart wrappers and RAII resource guards.

## 4. When Should I Avoid It?

- Avoid `Rc` / `RefCell` across threads or async tasks—they are `!Send` and `!Sync` (use `Arc` + `Mutex`/`RwLock`).
- Avoid `RefCell` when normal `&mut` borrowing works; runtime borrow panics trade compile-time safety for runtime checks.
- Avoid creating `Rc` reference cycles (`A -> B -> A`); break cycles with `Weak<T>`.

## 5. Basic Syntax

```rust
use std::cell::RefCell;
use std::rc::Rc;

let shared = Rc::new(RefCell::new(Vec::<String>::new()));
let writer = Rc::clone(&shared);
writer.borrow_mut().push("task".into());
```

## 6. Detailed Syntax

- **Custom `Deref` & `Drop`:** Implement `std::ops::Deref` (`type Target = T;`) and `Drop` (`fn drop(&mut self)`). Note: call `drop(val)` (`std::mem::drop`), never `val.drop()` directly.
- **Fallible RefCell borrow:** Use `cell.try_borrow_mut()` instead of `.borrow_mut()` when panicking on re-entrant borrows must be avoided.

## 7. Practical Examples

### [Repository Excerpt] Custom `MyBox<T>` (`Deref` + `Drop`) & `Rc<RefCell<T>>` Closures (`lessons/14_smart_pointers/src/main.rs#L284-L312, L363-L386`)

```rust
struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        println!("  [MyBox] dropping — cleanup runs before the inner value is freed");
    }
}

let counter = Rc::new(RefCell::new(0));
let visit = {
    let counter = Rc::clone(&counter);
    move || *counter.borrow_mut() += 1
};
```

## 8. Line-by-Line Explanation

1. `impl<T> Deref for MyBox<T>` — Enables `*my_box` and auto-deref coercions (`&MyBox<String>` → `&String` → `&str`).
2. `let counter = Rc::clone(&counter);` — Increments the reference count in O(1) without cloning the inner value, so the `move` closure owns its handle safely.

## 9. Common Mistakes

- **Stack overflow in recursive `Drop` (`14_smart_pointers/src/main.rs:329-332`):** Very deep `Box<List>` chains recurse on `Drop` and can overflow the stack unless dropped iteratively.
- **Borrowing across calls with `RefCell`:** Holding `let r = cell.borrow();` while invoking another function that calls `cell.borrow_mut()` panics at runtime.
- **Duplicate comment in Lesson 14 (`src/main.rs:231-235`):** Harmless editorial repetition in the lesson notes.

## 10. Compiler Errors and Solutions

- **`E0072: recursive type List has infinite size`**: Wrap the recursive variant field in `Box<List>`.
- **`E0277: Rc<RefCell<...>> cannot be sent between threads safely`**: Switch to `Arc<Mutex<...>>`.

## 11. Best Practices

- Prefer `Rc::clone(&x)` over `x.clone()` to visually distinguish cheap ref-count bumps from deep heap clones.
- Scope `borrow()` / `borrow_mut()` guards tightly in `{ ... }` blocks before calling external functions.

## 12. Performance Considerations

- `Box` incurs one heap allocation; `Rc` adds two `usize` counters (`strong` + `weak`); `Cell` has zero runtime overhead for `Copy` values.

## 13. Security Considerations

- Unbounded recursive `Box` trees parsed from untrusted input risk stack overflow during traversal or `Drop`.

## 14. Production-Quality Usage

- **Beginner-friendly:** `cell.borrow_mut().push(...)` held across helper calls.
- **Idiomatic:** Tight `{ cell.borrow_mut().push(...); }` guard scopes or `Cell<T>` for counters.
- **Production-ready:** `try_borrow_mut()` where re-entrancy is possible, `Weak<T>` for parent links to prevent leaks, and `Arc<Mutex<T>>` / channels for concurrent services.

## 15. Related Topics

- [Async, Concurrency & Arc<Mutex<T>>](/topics/async-concurrency-and-arc-mutex)
- [Traits & Generics](/topics/traits-and-generics)

## 16. Official Rust Documentation

- [The Rust Book — Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
- [Rust Standard Library — `std::rc::Rc`](https://doc.rust-lang.org/std/rc/struct.Rc.html)
