---
id: functions-and-expressions
title: Functions, Expressions, Never Type & Function Pointers
shortDescription: Statements vs expressions, implicit trailing returns, early `return`, diverging `!` functions, recursion, and `fn(...)` pointers.
category: rust-fundamentals
difficulty: beginner
tags:
  - functions
  - expressions
  - statements
  - never-type
  - fn-pointer
aliases:
  - statements vs expressions
  - implicit return
  - function pointers
prerequisites:
  - data-types-and-strings
related:
  - control-flow-and-matching
  - closures-and-iterators
projects:
  - 03_functions
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Functions
    url: https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
  - title: Rust Reference - Expressions
    url: https://doc.rust-lang.org/reference/expressions.html
---

## 1. What Is It?

**Quick Explanation:** Rust functions declare explicit parameter and return types (`fn add(a: i32, b: i32) -> i32`). Because Rust is expression-oriented, `{ ... }` blocks and `if`/`match` evaluate to values, and the final expression without a semicolon is returned implicitly.

**Deep Dive:** Distinguishing statements (which end in `;` and yield unit `()`) from expressions (which evaluate to a value) unlocks concise Rust: `let port = if dev { 3000 } else { 8080 };` and `{ let tmp = x + 1; tmp * 2 }`. Functions that diverge forever or panic return the never type `!`, which coerces to any expected type in `match` or `let-else` arms.

## 2. Why Does Rust Provide It?

Expression-based blocks remove redundant `mut result` boilerplate and ensure every branch produces a statically checked value of the exact same type.

## 3. When Should I Use It?

- **Trailing expressions:** Normal function endings and concise `if`/`match` branches.
- **Early `return`:** Guard clauses that exit fast on invalid inputs or edge cases (paired with `?` in fallible functions).
- **`fn(A) -> B` function pointers:** Lightweight dispatch tables when no environment capture is needed.

## 4. When Should I Avoid It?

- Avoid deep naive recursion (like exponential Fibonacci in Lesson 03) on untrusted input—prefer iteration to prevent stack overflow.
- Avoid `fn(...)` parameters when callers might pass capturing closures—prefer generic `F: Fn(...)` bounds.

## 5. Basic Syntax

```rust
fn square(x: i32) -> i32 {
    x * x // no semicolon -> implicit return
}

fn classify(n: i32) -> &'static str {
    if n < 0 {
        return "negative"; // early return
    }
    "non-negative"
}
```

## 6. Detailed Syntax

- **Block expression:** `let y = { let x = 3; x + 1 };` evaluates to `4`.
- **Never type `!`:** `fn fail() -> ! { panic!("..."); }`. Works seamlessly in `let Some(x) = opt else { return fail(); };`.
- **Function pointers vs items:** Each function has a unique zero-sized item type; `[add, multiply]` requires `[fn(i32, i32) -> i32; 2]` coercion.

## 7. Practical Examples

### [Repository Excerpt] Expressions, Early Return, Never Type & Higher-Order `fn` (`lessons/03_functions/src/main.rs#L72-L190`)

```rust
let y = {
    let x = 3;
    x + 1
};

let ops: [fn(i32, i32) -> i32; 3] = [add, largest, multiply];
for op in ops {
    println!("op(6, 7) = {}", op(6, 7));
}

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}
```

### [General Reference / Production Idiom] Iterative Fibonacci (Stack-Safe)

```rust
pub fn fibonacci_iter(n: u32) -> Option<u64> {
    let (mut a, mut b) = (0_u64, 1_u64);
    for _ in 0..n {
        let next = a.checked_add(b)?;
        a = b;
        b = next;
    }
    Some(a)
}
```

## 8. Line-by-Line Explanation

1. `let x = 3;` — Statement; produces no value.
2. `x + 1` — Trailing expression with no `;`, giving the block the value `4`.
3. `let ops: [fn(i32, i32) -> i32; 3]` — Explicitly coerces distinct function items into uniform function pointers.

## 9. Common Mistakes

- **Accidental trailing semicolon:** Putting `x * x;` causes `expected i32, found ()`.
- **Unchecked recursion overflow:** Lesson 03's `factorial(n: u64)` overflows `u64` at `n >= 21`, and naive `fibonacci` is O(2^n).

## 10. Compiler Errors and Solutions

- **`E0308: expected i32, found ()`**: Remove the trailing `;` on the final expression.
- **`E0308: if and else have incompatible types`**: Ensure all branches evaluate to the same type.

## 11. Best Practices

- Keep functions small and single-purpose with shallow nesting via early returns or `let-else`.
- Accept `&str` / `&[T]` in parameters and return owned types (`String` / `Vec<T>`) or borrows tied to inputs.

## 12. Performance Considerations

- Function items passed generically (`F: Fn`) can be inlined completely; `fn(...)` pointers perform an indirect call unless constant-folded.

## 13. Security Considerations

- Guard recursion depth on untrusted input (e.g., nested JSON or ASTs) to avoid stack-overflow DoS.

## 14. Production-Quality Usage

- **Beginner-friendly:** Recursive `fibonacci(n)` without overflow checks.
- **Idiomatic:** Generic `fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`.
- **Production-ready:** Iterative loop with `checked_add()` returning `Option`/`Result` on overflow.

## 15. Related Topics

- [Control Flow & Pattern Matching](/topics/control-flow-and-matching)
- [Closures & Iterators](/topics/closures-and-iterators)

## 16. Official Rust Documentation

- [The Rust Book — How Functions Work](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [Rust Reference — Function Pointer Types](https://doc.rust-lang.org/reference/types/function-pointer.html)
