---
id: ownership-and-borrowing
title: Ownership, Move Semantics & Borrowing
shortDescription: Rust's memory safety foundation—single ownership, move vs `Copy`, shared `&T` and exclusive `&mut T` references, and Non-Lexical Lifetimes.
category: ownership-and-memory
difficulty: beginner
tags:
  - ownership
  - borrowing
  - move
  - copy
  - references
  - nll
aliases:
  - Move vs Borrow
  - Copy vs Clone
  - borrow checker
prerequisites:
  - data-types-and-strings
related:
  - structs-and-methods
  - lifetimes-and-elision
  - smart-pointers-box-rc-refcell
projects:
  - 05_ownership
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Understanding Ownership
    url: https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
  - title: The Rust Book - References and Borrowing
    url: https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html
---

## 1. What Is It?

**Quick Explanation:** Every value in Rust has one owner variable; when that owner leaves scope, Rust drops the value automatically. Assigning or passing a heap-owning value *moves* ownership unless it implements `Copy`, whereas `&T` (shared) and `&mut T` (exclusive) let code borrow values without moving them.

**Deep Dive:** The borrow checker enforces **Aliasing XOR Mutability**: at any point in execution, a value can have any number of active `&T` readers OR at most one active `&mut T` writer—never both simultaneously. Under Non-Lexical Lifetimes (NLL), a borrow ends immediately after its last point of use, not necessarily at the closing brace `}`.

## 2. Why Does Rust Provide It?

Ownership and borrowing eliminate use-after-free, double-free, iterator invalidation, and data races entirely at compile time—without needing a garbage collector or runtime pause.

## 3. When Should I Use It?

- **Borrow (`&T` / `&str` / `&[T]`):** Whenever a function only reads data.
- **Mutable borrow (`&mut T`):** When a function updates a buffer, struct, or collection in place.
- **Move (`T`):** Constructors storing owned fields, sinks (`drop`, `consume`), and consuming state transitions (`Account::close(self)`).

## 4. When Should I Avoid It?

- Avoid `.clone()` everywhere just to silence the borrow checker—first check if borrowing (`&T`) or reordering uses (NLL) solves it cleanly.
- Avoid `&String` and `&Vec<T>` parameter types—prefer `&str` and `&[T]`.

## 5. Basic Syntax

```rust
let s = String::from("hello");
let len = measure(&s);   // immutable borrow; `s` remains valid
let moved = s;           // ownership moves to `moved`; `s` is invalid

let mut buf = String::from("hi");
append_bang(&mut buf);   // exclusive mutable borrow
```

## 6. Detailed Syntax

- **`Copy` types:** Stack-only values (`i32`, `bool`, `char`, `&T`, structs of `Copy` fields with no `Drop`) copy implicitly.
- **`Clone`:** Explicit `.clone()` duplicates heap buffers when two independent owners are genuinely required.
- **NLL (Non-Lexical Lifetimes):**
  ```rust
  let mut v = vec![1, 2];
  let r = &v[0];
  println!("{r}"); // last use of `r`
  v.push(3);       // valid! `&v[0]` already ended
  ```

## 7. Practical Examples

### [Repository Excerpt] Ownership Move, Borrowing & `HashMap` Lifecycle (`lessons/05_ownership/src/main.rs#L52-L64, L305-L329`)

```rust
let s = String::from("hello");
let t = s; // ownership moved from s to t

if let Some(user) = store.get_mut("alice") {
    user.login_count += 1; // mutate through &mut User borrow
}

if let Some(user) = store.remove("bob") {
    println!("removed {} ({} login(s))", user.username, user.login_count);
} // `user` dropped here
```

### [General Reference / Production Idiom] Idiomatic Slice Parameters

```rust
pub fn count_containing(lines: &[String], needle: &str) -> usize {
    lines.iter().filter(|line| line.contains(needle)).count()
}
```

## 8. Line-by-Line Explanation

1. `let t = s;` — Transfers ownership of the `String` (pointer, length, capacity) to `t`; `s` is statically invalidated so it cannot cause a double-free.
2. `store.get_mut("alice")` — Returns `Option<&mut User>`, letting callers mutate fields directly inside the map without removing or cloning.
3. `store.remove("bob")` — Transfers ownership of `User` out of the `HashMap` into local `user`, which drops at the end of the `if let` block.

## 9. Common Mistakes

- **Taking `&String` or `&Vec<String>`:** Lesson 05 (`src/main.rs:167, 241`) intentionally shows `&String` and `&Vec<String>` (`clippy::ptr_arg`), noting `&str` and `&[String]` are more idiomatic.
- **Testing NLL with unused borrows:** Creating `let a = &mut s; let b = &mut s;` compiles if `a` is never used after `b` is created.
- **Allocating inside in-place updates:** `*line = line.replace("ERROR", "CRITICAL")` allocates a new `String` for every line, even ones without `"ERROR"` (check `contains` first).

## 10. Compiler Errors and Solutions

- **`E0382: borrow of moved value`**: Borrow (`&val`) at the earlier call site or `.clone()` if an independent copy is needed.
- **`E0502: cannot borrow as mutable because it is also borrowed as immutable`**: Finish reading the immutable borrow before mutating.
- **`E0499: cannot borrow as mutable more than once at a time`**: Scope the first `&mut` block or use `slice.split_at_mut()`.

## 11. Best Practices

- Accept `&str` and `&[T]` in read-only functions.
- Keep `&mut` borrows tight inside small scopes.
- Use `std::mem::take` / `std::mem::replace` when moving fields out of `&mut self`.

## 12. Performance Considerations

- Moving a `String` or `Vec<T>` only copies 24 bytes on the stack—never the heap buffer.
- Exclusivity of `&mut T` enables aggressive LLVM aliasing optimizations.

## 13. Security Considerations

- Compile-time ownership tracking eliminates use-after-free, double-free, and buffer overreads in safe Rust.

## 14. Production-Quality Usage

- **Beginner-friendly:** `fn count_containing(lines: &Vec<String>, needle: &str) -> usize`
- **Idiomatic:** `fn count_containing(lines: &[String], needle: &str) -> usize`
- **Production-ready:** Avoid unnecessary allocations in hot loops (`if line.contains("ERROR") { *line = line.replacen("ERROR", "CRITICAL", 1); }`).

## 15. Related Topics

- [Structs & Methods](/topics/structs-and-methods)
- [Lifetimes & Elision](/topics/lifetimes-and-elision)
- [Smart Pointers: Box, Rc & RefCell](/topics/smart-pointers-box-rc-refcell)

## 16. Official Rust Documentation

- [The Rust Book — Understanding Ownership](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [The Rustonomicon — Aliasing](https://doc.rust-lang.org/nomicon/aliasing.html)
