---
id: enums-and-pattern-matching
title: Enums, Algebraic Data Types & Pattern Matching
shortDescription: Unit, tuple, and struct enum variants, `impl` on enums, `@` range bindings, `if let`, `while let`, and state machines.
category: types-and-data-structures
difficulty: beginner
tags:
  - enums
  - pattern-matching
  - state-machine
  - if-let
  - while-let
aliases:
  - algebraic data types
  - match arms
  - or-patterns
prerequisites:
  - control-flow-and-matching
  - structs-and-methods
related:
  - option-and-result-error-handling
  - serde-serialization-and-json
projects:
  - 07_enums_and_pattern_matching
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Enums and Pattern Matching
    url: https://doc.rust-lang.org/book/ch06-00-enums.html
  - title: Rust Reference - Patterns
    url: https://doc.rust-lang.org/reference/patterns.html
---

## 1. What Is It?

**Quick Explanation:** Rust `enum`s are tagged unions whose variants can carry no data (unit), unnamed fields (tuple), or named fields (struct). Combined with `impl` blocks, exhaustive `match`, `if let`, `while let`, and `@` bindings, enums model state machines and protocol messages safely.

**Deep Dive:** Unlike C/Java integer enums, each Rust enum variant is a distinct constructor carrying only the data relevant to that state. The compiler guarantees via exhaustive matching that every variant is handled—even when you add a new variant months later.

## 2. Why Does Rust Provide It?

Enums make illegal states unrepresentable: an `Order::Pending` cannot accidentally carry a shipping tracking code, and `AppError::NotFound` carries only its context string while `AppError::Database` wraps `sqlx::Error`.

## 3. When Should I Use It?

- State machines (`Order`, `TenantStatus`), event buses (`Event`, `Message`), custom error types (`AppError`), and polymorphic Serde payloads.
- `if let` / `let-else` when handling one variant and returning/ignoring others.
- `while let` when draining `Vec::pop()` or `Iterator::next()`.

## 4. When Should I Avoid It?

- Avoid enums when callers outside your crate must add arbitrary open-ended implementations—use a `trait` instead.
- Avoid putting a huge struct inside one variant by value if most instances use tiny variants—wrap the huge payload in `Box<BigPayload>`.

## 5. Basic Syntax

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}
```

## 6. Detailed Syntax

- **Range + `@` bindings:** `n @ 13..=19 => println!("{n}: teenager")` captures the matched value while testing the range.
- **Or-patterns & ignoring fields:** `Order::Delivered | Order::Cancelled { .. } => ...`.
- **State transition on `&mut self`:** `*self = Order::Cancelled { reason: reason.to_string() };`.

## 7. Practical Examples

### [Repository Excerpt] Enum State Machine & `@` Bindings (`lessons/07_enums_and_pattern_matching/src/main.rs#L147-L152, L305-L315`)

```rust
match age {
    n @ 13..=19 => println!("{n}: teenager"),
    n @ 20..=35 => println!("{n}: young professional"),
    _ => println!("{age}: veteran"),
}

fn cancel(&mut self, reason: &str) -> Result<(), &'static str> {
    match self {
        Order::Delivered | Order::Cancelled { .. } => Err("too late to cancel"),
        Order::Pending | Order::Paid { .. } | Order::Shipped { .. } => {
            *self = Order::Cancelled { reason: reason.to_string() };
            Ok(())
        }
    }
}
```

## 8. Line-by-Line Explanation

1. `n @ 13..=19` — Matches integers from 13 to 19 inclusive and binds the matched integer to `n`.
2. `Order::Delivered | Order::Cancelled { .. }` — Or-pattern matching either variant while ignoring `Cancelled`'s `reason` field via `..`.
3. `*self = Order::Cancelled { ... };` — Replaces the enum value in place through `&mut self`.

## 9. Common Mistakes

- **Silent failure in demo flow (`07_enums_and_pattern_matching/src/main.rs:337-340`):** `if let Err(e) = order.ship(...)` prints the error without returning early, letting the next print line assume shipping succeeded.
- **Using `_ =>` too broadly on state machines:** Catch-all `_ =>` arms hide missing cases when you add a new enum variant; match variants explicitly where possible.

## 10. Compiler Errors and Solutions

- **`E0004: non-exhaustive patterns`**: Handle the newly added variant explicitly in every `match`.
- **`E0507: cannot move out of *self`**: Match on `&self` or use `std::mem::replace(self, ...)` if moving owned fields out of `&mut self`.

## 11. Best Practices

- Prefer explicit variant arms over `_` in domain state transitions so the compiler audits every new variant.
- Derive `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` on fieldless enums (like `Priority` in Lesson 11 and `TenantStatus` in Lesson 25).

## 12. Performance Considerations

- Rust uses niche optimization (`Option<&T>`, `Option<NonZeroU64>`, `Option<Box<T>>` take zero extra tag bytes).
- Large enum variants inflate every enum instance to `max(variant_sizes) + discriminant`; box outliers.

## 13. Security Considerations

- Exhaustive `match` on authorization/tenant states (`TenantStatus::Active` vs `Suspended`) prevents fail-open defaults.

## 14. Production-Quality Usage

- **Beginner-friendly:** Returning `Result<(), &'static str>` from transitions.
- **Idiomatic:** Returning a dedicated `OrderTransitionError` enum implementing `Display` and `std::error::Error`.
- **Production-ready:** Explicit variant matching (no catch-all `_`), validated payloads (`u64` positive amounts), and typestate wrappers when transitions must be enforced at compile time.

## 15. Related Topics

- [Option & Result Error Handling](/topics/option-and-result-error-handling)
- [Serde Serialization & JSON](/topics/serde-serialization-and-json)

## 16. Official Rust Documentation

- [The Rust Book — Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [Rust Reference — Patterns](https://doc.rust-lang.org/reference/patterns.html)
