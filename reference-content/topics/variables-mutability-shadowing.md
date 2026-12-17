---
id: variables-mutability-shadowing
title: Variables, Mutability, Constants & Shadowing
shortDescription: Immutability by default (`let`), opt-in mutation (`let mut`), compile-time `const`, and type-changing shadowing.
category: rust-fundamentals
difficulty: beginner
tags:
  - variables
  - mutability
  - shadowing
  - const
  - let
aliases:
  - let vs mut
  - let vs const
  - variable shadowing
prerequisites: []
related:
  - data-types-and-strings
  - ownership-and-borrowing
projects:
  - 01_variables_and_mutability
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Variables and Mutability
    url: https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html
  - title: Rust By Example - Variable Bindings
    url: https://doc.rust-lang.org/rust-by-example/variable_bindings.html
---

## 1. What Is It?

**Quick Explanation:** In Rust, `let` creates an immutable variable by default, `let mut` opts into reassignment or in-place mutation, `const` defines a compile-time constant with an explicit type, and shadowing (`let x = ...; let x = ...;`) rebinds the same name to a new value—potentially with a new type.

**Deep Dive:** Rust flips the convention of C-like languages where variables are mutable by default. A binding without `mut` is an explicit contract: readers and the compiler know the binding won't be reassigned or mutated through that name. When you transform data across stages (e.g., raw string → parsed integer → validated struct), shadowing lets you reuse a descriptive name without leaving intermediate mutable variables alive.

## 2. Why Does Rust Provide It?

Default immutability eliminates accidental state corruption across large functions and clarifies intent during code review. Making `mut` explicit concentrates mutation into visible regions, while shadowing avoids noisy names like `raw_port`, `parsed_port`, `final_port`.

## 3. When Should I Use It?

- **`let` (immutable):** Every binding that is computed once and only read afterward (the default choice).
- **`let mut`:** Loop accumulators, builders, buffers (`String::push_str`, `Vec::push`), and state structs updated in place.
- **`const`:** Compile-time domain limits, protocol headers, SQL/Lua literals, and time constants (`KEY_PREFIX`, `MAX_POINTS`).
- **Shadowing:** Parsing/normalizing input (`trim`, `parse`) into an immutable final value.

## 4. When Should I Avoid It?

- Avoid `let mut` when a single expression (`if`, `match`, or iterator pipeline) produces the final immutable value directly.
- Avoid excessive shadowing of different types in long functions if it makes readers lose track of what type `x` currently holds.

## 5. Basic Syntax

```rust
let retries = 3;                // immutable i32
let mut count = 0;              // mutable i32
count += 1;

const MAX_RETRIES: u32 = 5;     // compile-time constant (type required)

let raw = "42";
let raw: i32 = raw.parse().unwrap_or(0); // shadowed with new type
```

## 6. Detailed Syntax

- **Type inference vs annotation:** `let port: u16 = 3000;` constrains numeric literals; `let x = 42;` defaults to `i32` (and `f64` for floats).
- **Digit separators:** `100_000`, `0xff_u8`, `1_000_000_u64` improve readability with zero runtime effect.
- **Scope-bound shadowing:** A shadowed binding inside `{ let x = x * 2; }` ends at `}`, restoring the outer `x`.

## 7. Practical Examples

### [Repository Excerpt] Shadowing & Constants (`lessons/01_variables_and_mutability/src/main.rs#L79-L110`)

```rust
let parsed = "42".parse::<i32>().unwrap(); // i32
let parsed = parsed * 2;                   // still i32
let parsed = parsed.to_string();           // now it's a String!

const MAX_POINTS: u32 = 100_000;
const SECONDS_PER_MINUTE: u64 = 60;
const MINUTES_PER_HOUR: u64 = 60;
const HOURS_PER_DAY: u64 = 24;
```

### [General Reference / Production Idiom] Computing Constants at Compile Time

```rust
const SECONDS_PER_DAY: u64 = 60 * 60 * 24;

pub fn clamp_retries(requested: u32) -> u32 {
    requested.min(MAX_RETRIES)
}
const MAX_RETRIES: u32 = 10;
```

## 8. Line-by-Line Explanation

1. `let parsed = "42".parse::<i32>().unwrap();` — Turbofish `::<i32>` tells `.parse()` which `FromStr` implementation to run.
2. `let parsed = parsed * 2;` — Shadows the previous `i32` binding with a doubled `i32`.
3. `let parsed = parsed.to_string();` — Shadows again, changing type from `i32` to heap-allocated `String`.
4. `const SECONDS_PER_DAY: u64 = ...;` — Evaluated by the compiler; unlike `let`, `const` cannot be shadowed in the same scope.

## 9. Common Mistakes

- **Shadowing pitfall observed in Lesson 01 (`src/main.rs:80-81`):** `let spaces = "   "; let spaces = spaces.len(); println!("'{spaces}' has length {spaces}");` prints `'3' has length 3` because the second `spaces` replaced the original `&str` before `println!`.
- **Using `let` for compile-time expressions:** In Lesson 01 (`src/main.rs:109`), `seconds_in_a_day` used `let` instead of `const`, missing compile-time evaluation.
- **Trying to mutate type via `let mut`:** `let mut x = "hi"; x = x.len();` fails because `mut` keeps the original type.

## 10. Compiler Errors and Solutions

- **`E0384: cannot assign twice to immutable variable`**: Add `mut` if mutation is intentional, or re-bind with `let` if transforming to a new value.
- **`missing type for const item`**: Add an explicit type annotation (`const PORT: u16 = 3000;`).

## 11. Best Practices

- Keep bindings immutable (`let`) unless mutation is clearly local and necessary.
- Name `const` items in `SCREAMING_SNAKE_CASE` and define shared limits at module scope.
- Use shadowing to narrow types (`Option<String>` → `String` via `let Some(val) = opt else { ... };`).

## 12. Performance Considerations

- `let` vs `let mut` compiles to identical machine code; immutability is a compile-time safety check with zero runtime cost.
- `const` values are folded at compile time and inlined, avoiding runtime initialization overhead.

## 13. Security Considerations

- Prefer `const` or validated startup config over mutable `static mut` globals (which require `unsafe` and risk data races).
- Avoid `.unwrap()` when shadowing parsed user input; return `Result` or use `unwrap_or` / `?`.

## 14. Production-Quality Usage

- **Beginner-friendly:** `let parsed = input.parse::<i32>().unwrap();` (only safe on hardcoded literals).
- **Idiomatic:** `let parsed: i32 = input.trim().parse()?;`
- **Production-ready:** Validate bounds right after shadowing:
  ```rust
  pub fn parse_port(raw: &str) -> Result<u16, String> {
      let port: u16 = raw.trim().parse().map_err(|e| format!("invalid port: {e}"))?;
      if port == 0 {
          return Err("port 0 is not allowed".into());
      }
      Ok(port)
  }
  ```

## 15. Related Topics

- [Data Types & Strings](/topics/data-types-and-strings)
- [Ownership & Borrowing](/topics/ownership-and-borrowing)

## 16. Official Rust Documentation

- [The Rust Book — Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [The Rust Reference — Constant Items](https://doc.rust-lang.org/reference/items/constant-items.html)
