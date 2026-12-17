---
id: control-flow-and-matching
title: Control Flow, Loops & Pattern Matching Basics
shortDescription: Strict `bool` conditionals, `loop` with `break value`, `while`, `for` ranges, loop labels, and exhaustive `match`.
category: rust-fundamentals
difficulty: beginner
tags:
  - control-flow
  - match
  - loop
  - for
  - if
aliases:
  - loops
  - match expression
  - loop labels
prerequisites:
  - functions-and-expressions
related:
  - enums-and-pattern-matching
  - closures-and-iterators
projects:
  - 04_control_flow
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Control Flow
    url: https://doc.rust-lang.org/book/ch03-05-control-flow.html
  - title: The Rust Book - Match Control Flow
    url: https://doc.rust-lang.org/book/ch06-02-match.html
---

## 1. What Is It?

**Quick Explanation:** Rust provides `if`/`else` expressions (requiring strictly `bool` conditions), three loop constructs (`loop`, `while`, `for`), labeled breaks (`'outer: for`), and exhaustive `match` expressions with guards and destructuring.

**Deep Dive:** `loop` is Rust's dedicated infinite loop that can return a value (`break result;`), while `for` iterates safely over ranges (`1..=5`) and collections without off-by-one indexing bugs. `match` checks every possible value at compile time, catching unhandled states immediately when variants or cases are added.

## 2. Why Does Rust Provide It?

Implicit integer truthiness (`if (x = 0)`) and forgotten `switch` `break`/cases are major sources of C/JS bugs. Rust eliminates them with strict `bool` conditions, non-fallthrough `match` arms, and compile-time exhaustiveness.

## 3. When Should I Use It?

- **`for x in iter`:** Iterating collections, slices, or integer ranges (`0..10`, `1..=10`).
- **`loop { ... break val; }`:** Retry loops or polling until a condition produces a result.
- **`match`:** Multi-way branching, tuple/enum destructuring, and range classification.
- **`'label: for`:** Exiting nested loops cleanly without boolean flag variables.

## 4. When Should I Avoid It?

- Avoid `while i < vec.len()` with manual indexing when `for item in &vec` or `.iter().enumerate()` works—iterators avoid bounds checks and index bugs.
- Avoid `match` when a single case matters—use `if let` or `let-else`.

## 5. Basic Syntax

```rust
let kind = match status_code {
    200..=299 => "success",
    401 | 403 => "auth error",
    404 => "not found",
    _ => "other",
};
```

## 6. Detailed Syntax

- **Guards:** `(x, y) if x == y => ...` refines a pattern with a boolean check.
- **Exclusive vs inclusive ranges:** `0..5` yields `0,1,2,3,4`; `0..=5` includes `5`.
- **Loop value return:** `let found = 'outer: for i in 1..=3 { ... };` or `let v = loop { break 42; };`.

## 7. Practical Examples

### [Repository Excerpt] Match Destructuring, Guards & Labeled Loop Break (`lessons/04_control_flow/src/main.rs#L102-L109, L383-L390`)

```rust
match point {
    (0, 0) => println!("origin"),
    (x, 0) => println!("on the x-axis at {x}"),
    (0, y) => println!("on the y-axis at {y}"),
    (x, y) if x == y => println!("on the diagonal: ({x}, {y})"),
    (x, y) => println!("generic point ({x}, {y})"),
}

'outer: for i in 1..=3 {
    for j in 1..=3 {
        if i * j == 6 {
            found = Some((i, j));
            break 'outer;
        }
    }
}
```

## 8. Line-by-Line Explanation

1. `(x, y) if x == y` — Destructures tuple into `x` and `y`, then runs the guard condition; if false, falls through to the next arm.
2. `'outer: for i in 1..=3` — Names the outer loop `'outer`.
3. `break 'outer;` — Exits both inner and outer loops at once.

## 9. Common Mistakes

- **Arm ordering:** Putting `Event::KeyPress(key)` before `Event::KeyPress('q')` makes `'q'` unreachable.
- **Case-insensitive allocation in loops:** Calling `.to_lowercase() == "alice"` (Lesson 04 `src/main.rs:251`) allocates a `String` every check; use `.eq_ignore_ascii_case("alice")` for ASCII.

## 10. Compiler Errors and Solutions

- **`non-exhaustive patterns: _ not covered`**: Handle all remaining cases or add `_ => ...`.
- **`E0308: expected bool, found integer`**: Write explicit comparisons (`count > 0`) instead of `if count`.

## 11. Best Practices

- Prefer `.iter().enumerate()` over manual `let mut i = 0; while i < len`.
- Avoid `if cond { true } else { false }`—evaluate `cond` directly (`let can_vote = age >= 18;`).

## 12. Performance Considerations

- Iterating slices with `for x in slice` lets LLVM elide per-element bounds checks that manual `slice[i]` indexing can incur.

## 13. Security Considerations

- Exhaustive `match` on permissions, auth outcomes, and HTTP status branches prevents silent fall-through bugs when new enum variants are added.

## 14. Production-Quality Usage

- **Beginner-friendly:** `let mut i = 0; loop { if i >= items.len() { break; } ... i += 1; }`
- **Idiomatic:** `for (i, item) in items.iter().enumerate() { ... }`
- **Production-ready:** Combine `match` exhaustiveness with `let-else` early returns and zero-allocation `.eq_ignore_ascii_case()` checks.

## 15. Related Topics

- [Enums & Pattern Matching](/topics/enums-and-pattern-matching)
- [Closures & Iterators](/topics/closures-and-iterators)

## 16. Official Rust Documentation

- [The Rust Book — Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [Rust By Example — `match`](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
