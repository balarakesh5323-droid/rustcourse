---
id: data-types-and-strings
title: Data Types, UTF-8 Strings, Tuples & Arrays
shortDescription: Fixed-width integers, overflow semantics, `bool`, 4-byte `char`, `String` vs `&str`, tuples, arrays, and `type` aliases.
category: rust-fundamentals
difficulty: beginner
tags:
  - data-types
  - String
  - str
  - utf-8
  - tuples
  - arrays
aliases:
  - String vs &str
  - scalar types
  - slices
prerequisites:
  - variables-mutability-shadowing
related:
  - ownership-and-borrowing
  - collections-vec-string-hashmap
projects:
  - 02_data_types
  - 27_strings_and_slices
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Data Types
    url: https://doc.rust-lang.org/book/ch03-02-data-types.html
  - title: std::primitive::str
    url: https://doc.rust-lang.org/std/primitive.str.html
---

## 1. What Is It?

**Quick Explanation:** Rust is statically typed with explicit-width integers (`i8`–`i128`, `u8`–`u128`, `isize`, `usize`), IEEE-754 floats (`f32`, `f64`), `bool`, 4-byte Unicode `char`, UTF-8 strings (`String` and `&str`), fixed-length tuples `(T1, T2)`, and fixed-length arrays `[T; N]`.

**Deep Dive:** Unlike dynamic languages where numbers silently widen or strings index by code unit, Rust makes representation explicit. Integer arithmetic panics on overflow in debug builds and wraps in release builds unless you explicitly choose `wrapping_*`, `checked_*`, or `saturating_*`. Strings are guaranteed valid UTF-8, which prevents `s[0]` byte indexing from splitting multi-byte characters.

## 2. Why Does Rust Provide It?

Explicit widths (`u16` for ports, `i64` for Postgres `BIGINT`, `usize` for slice indices) eliminate platform-dependent integer bugs, while UTF-8 guarantees prevent encoding corruption at system boundaries.

## 3. When Should I Use It?

- **`usize`:** Lengths, indices, and capacities.
- **`i64` / `u64`:** Financial cents, database IDs, timestamps, byte sizes.
- **`&str`:** Read-only string parameters and string literals.
- **`String`:** Owned heap text that you build, mutate, or store in structs.
- **Tuples / Arrays:** Small fixed groupings (return pairs, `[0; 8]` fixed buffers).

## 4. When Should I Avoid It?

- Avoid `f32`/`f64` for money—use integer cents (`i64` as in Lesson 06 `Account`) or a decimal crate.
- Avoid `type` aliases (`type Kilometres = i32`) when you need compile-time protection against mixing units—use a newtype struct (`struct Kilometres(i32)`).

## 5. Basic Syntax

```rust
let count: usize = 10;
let price_cents: i64 = 1_999;
let crab: char = '🦀';
let pair: (&str, u16) = ("localhost", 3000);
let zeros: [i32; 4] = [0; 4];
```

## 6. Detailed Syntax

- **Overflow-safe integer methods:** `checked_add` (`Option`), `saturating_add` (clamped, used in Lesson 18 pagination `page.saturating_sub(1)`), `wrapping_add` (modular wrap).
- **Safe indexing:** `arr.get(idx)` returns `Option<&T>`, avoiding out-of-bounds panics.
- **String length vs char count:** `s.len()` returns **bytes**; `s.chars().count()` counts Unicode scalar values.

## 7. Practical Examples

### [Repository Excerpt] Wrapping Math, `String` vs `&str`, & Safe `.get()` (`lessons/02_data_types/src/main.rs#L93-L236`)

```rust
let wrapped = 255_u8.wrapping_add(1); // 0

let mut owned = String::from("hello");
owned.push_str(", Rust!");
let slice: &str = &owned;
let literal: &str = "literals are &str";

let nums = [1, 2, 3, 4, 5];
match nums.get(10) {
    Some(v) => println!("got {v}"),
    None => println!("nums.get(10) returned None — no panic"),
}
```

### [General Reference / Production Idiom] Checked Arithmetic on Untrusted Pagination

```rust
pub fn compute_offset(page: u32, per_page: u32) -> Option<u32> {
    page.saturating_sub(1).checked_mul(per_page.min(100))
}
```

## 8. Line-by-Line Explanation

1. `255_u8.wrapping_add(1)` — Explicitly documents wrap-around semantics instead of relying on debug vs release behavior.
2. `let slice: &str = &owned;` — Coerces `&String` to `&str` (a 16-byte pointer+length fat pointer) with zero heap allocation.
3. `nums.get(10)` — Returns `None` cleanly instead of panicking on index `10`.

## 9. Common Mistakes

- **Byte vs character length:** Checking `name.len() == 5` (seen in Lesson 04 `src/main.rs:299`) measures UTF-8 bytes (`"café".len()` is `5`, not `4`). Use `chars().count()` when counting characters.
- **Unchecked multiplication:** In Lesson 18 (`src/main.rs:806`), `page.saturating_sub(1) * per_page` multiplies two `u32`s from query input without `checked_mul` or clamping `per_page`.
- **Direct slicing `&s[0..n]`:** Panics if `n` lands inside a multi-byte character or past `s.len()`.

## 10. Compiler Errors and Solutions

- **`E0308: mismatched types` on mixed math (`7.0 / 2.0 * 2`):** Rust never auto-promotes integer literals to `f64` in float expressions—write `2.0`.
- **`E0277: the type str cannot be indexed by {integer}`:** Use `.chars().nth(i)` or `.as_bytes()[i]` depending on whether you want Unicode scalars or raw bytes.

## 11. Best Practices

- Prefer `checked_*` or `saturating_*` arithmetic on user-supplied numbers (pagination, money, byte offsets).
- Use `.get(idx)` or slice patterns (`[first, rest @ ..]`) over unchecked `[idx]`.
- Store integer cents or basis points rather than `f64` for financial data.

## 12. Performance Considerations

- `&str` and `&[T]` are 16-byte fat pointers with zero heap overhead.
- `s.len()` is O(1); `s.chars().count()` is O(n) because UTF-8 is variable-width.

## 13. Security Considerations

- Untrusted string indices or multiplication (`page * per_page`) can trigger panics/DoS if not bounded with `.get()`, `.checked_mul()`, and `.min(MAX)`.

## 14. Production-Quality Usage

- **Beginner-friendly:** `let first = owned.chars().next().unwrap();`
- **Idiomatic:** `let first = owned.chars().next().unwrap_or_default();`
- **Production-ready:** Validate lengths, bounds, and arithmetic overflow explicitly at API boundaries using `checked_mul` and `.get(...)`.

## 15. Related Topics

- [Variables, Mutability, Constants & Shadowing](/topics/variables-mutability-shadowing)
- [Ownership & Borrowing](/topics/ownership-and-borrowing)
- [Collections: Vec, String & HashMap](/topics/collections-vec-string-hashmap)

## 16. Official Rust Documentation

- [The Rust Book — Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Rust Standard Library — `str`](https://doc.rust-lang.org/std/primitive.str.html)
