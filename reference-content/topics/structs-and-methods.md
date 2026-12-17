---
id: structs-and-methods
title: Structs, Newtypes, Methods & Derived Traits
shortDescription: Named, tuple, and unit structs, struct update syntax, `&self` / `&mut self` / `self` receivers, and `#[derive(...)]`.
category: types-and-data-structures
difficulty: beginner
tags:
  - structs
  - methods
  - impl
  - newtype
  - derive
aliases:
  - Struct vs Enum
  - tuple struct
  - associated functions
prerequisites:
  - ownership-and-borrowing
related:
  - enums-and-pattern-matching
  - traits-and-generics
  - modules-crates-and-workspaces
projects:
  - 06_structs
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Using Structs
    url: https://doc.rust-lang.org/book/ch05-00-structs.html
  - title: Rust API Guidelines - Type Safety
    url: https://rust-lang.github.io/api-guidelines/type-safety.html
---

## 1. What Is It?

**Quick Explanation:** Structs group related data into custom types: named-field structs (`struct User { ... }`), tuple structs (`struct Meters(f64);`), and zero-sized unit structs (`struct Ping;`). Behavior lives in `impl` blocks using associated functions (`User::new`) and methods (`&self`, `&mut self`, `self`).

**Deep Dive:** Separating data layout (`struct`) from behavior (`impl`) keeps structs compact and value-oriented. Method receivers encode ownership contracts directly into the API: `&self` inspects, `&mut self` mutates in place, and `self` consumes the value—allowing the compiler to forbid calling methods on a closed resource (`Account::close(self)`).

## 2. Why Does Rust Provide It?

Structs enforce domain invariants via private fields + constructors, prevent unit/ID mix-ups via zero-cost newtypes (`UserId` vs `TenantId`), and avoid heap indirection by default.

## 3. When Should I Use It?

- **Named structs:** Domain entities, configuration structs, HTTP DTOs.
- **Tuple structs (newtypes):** Distinct nominal IDs (`UserId(u64)`), currency cents, units (`Meters(f64)`).
- **Unit structs:** Marker types, error singletons (`AuthFailed` in Lesson 22), zero-sized trait anchors.
- **Consuming `self` methods:** One-shot transitions (`close`, `into_record`, `build`).

## 4. When Should I Avoid It?

- Avoid modeling mutually exclusive states with optional struct fields—use an `enum` instead.
- Avoid `pub` struct fields when invariants (such as non-negative balance or validated slug) must hold across all mutations.

## 5. Basic Syntax

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}
```

## 6. Detailed Syntax

- **Field init shorthand & update syntax:** `User { email, ..user }` moves non-`Copy` fields out of `user` while copying `Copy` fields.
- **Derives:** `#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]` generates standard traits when all fields support them.

## 7. Practical Examples

### [Repository Excerpt] Update Syntax & Consuming `close(self)` (`lessons/06_structs/src/main.rs#L75-L79, L317-L336`)

```rust
let email = String::from("alice@newmail.com");
let renamed = User {
    email,
    ..user
};

fn withdraw(&mut self, cents: i64) -> bool {
    if cents > self.balance_cents {
        return false;
    }
    self.balance_cents -= cents;
    true
}

fn close(self) -> String {
    format!("Account of {} closed with {} cents remaining", self.owner, self.balance_cents)
}
```

### [General Reference / Production Idiom] Non-Negative Validation in `Account`

```rust
pub fn withdraw(&mut self, cents: u64) -> Result<(), &'static str> {
    let cents = i64::try_from(cents).map_err(|_| "amount too large")?;
    if cents == 0 {
        return Err("amount must be positive");
    }
    if cents > self.balance_cents {
        return Err("insufficient funds");
    }
    self.balance_cents -= cents;
    Ok(())
}
```

## 8. Line-by-Line Explanation

1. `let renamed = User { email, ..user };` — Reuses remaining fields from `user`; since `user.username` is `String`, `user` is partially moved.
2. `fn close(self) -> String` — Takes `self` by value, guaranteeing at compile time that `account` cannot be deposited into or withdrawn from after closing.

## 9. Common Mistakes

- **Signed integer loopholes (`06_structs/src/main.rs:312-323`):** `Account::deposit(cents: i64)` and `withdraw(cents: i64)` do not reject negative numbers (`withdraw(-100)` actually increases the balance!).
- **Asymmetric constructor types:** Mixing `&str` and `String` (`User::new(username: &str, email: String)`) surprises callers; use uniform `&str` or `impl Into<String>`.

## 10. Compiler Errors and Solutions

- **`E0382: borrow of partially moved value: user`**: Only access remaining unmoved `Copy` fields or `.clone()` before `..user`.
- **`E0277: f64 doesn't implement Eq`**: Remove `Eq`/`Hash` from structs containing floats (`PartialEq` is supported).

## 11. Best Practices

- Keep domain struct fields private and expose `pub fn new(...) -> Result<Self, ...>` + `&str`/`Copy` getters (demonstrated in Lesson 11 `Task`).
- Store money in integer cents (`i64`/`u64`) rather than floats.

## 12. Performance Considerations

- Rust may reorder struct fields to minimize alignment padding (`#[repr(C)]` only when FFI requires fixed layout).
- Zero-sized unit structs occupy 0 bytes and compile away completely.

## 13. Security Considerations

- Always validate numeric sign and range (`cents > 0`, `u64` vs `i64`) at financial or authorization boundaries.

## 14. Production-Quality Usage

- **Beginner-friendly:** `fn withdraw(&mut self, cents: i64) -> bool`
- **Idiomatic:** `fn withdraw(&mut self, cents: u64) -> Result<(), AccountError>`
- **Production-ready:** Private fields + validated `u64` cent amounts + checked arithmetic (`checked_add`/`checked_sub`) + consuming `close(self)` state transition.

## 15. Related Topics

- [Enums & Pattern Matching](/topics/enums-and-pattern-matching)
- [Modules, Crates & Workspaces](/topics/modules-crates-and-workspaces)

## 16. Official Rust Documentation

- [The Rust Book — Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book — Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
