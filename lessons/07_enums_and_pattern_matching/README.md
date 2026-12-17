# Lesson 07 — Enums and Pattern Matching

## Concepts covered

| Concept | Key idea |
|---|---|
| Enum | A type that is ONE OF named variants; each variant may carry data. Shapes: none (`Quit`), tuple-style (`Write(String)`), struct-style (`Move { x, y }`). |
| Sum type | A value holds exactly ONE variant at a time — the type is the *sum* of its possibilities. |
| Exhaustiveness | `match` must cover every variant — forget one and it won't compile. |
| `@` bindings | `n @ 13..=19` — match a pattern AND keep the matched value in a variable. |
| Tuple matching | `match (a, b) { (Some(x), None) => ... }` — destructure combined values in one step. |
| `if let` | Shorthand for matching only ONE pattern; everything else falls through silently. |
| `while let` | Loop WHILE a pattern matches — e.g. `while let Some(x) = stack.pop()` drains a Vec. |
| `Option<T>` | `Some(T)` / `None` — Rust's replacement for null. The compiler forces you to handle `None`. |
| `unwrap` / `expect` / `unwrap_or` | Panic on `None` / panic with YOUR message / return a fallback instead. |
| `Result<T, E>` | `Ok(T)` / `Err(E)` — for operations that can fail: parsing, I/O, network. |
| `?` operator | "If `Err`, return early with it; if `Ok`, unwrap the value." The match you'd otherwise write, in one character. |
| Enums with methods | `impl` works on enums too — `describe(&self)` matching on `self`, destructuring per variant. |
| State machines | States as enum variants + transition methods returning `Result` = illegal states unrepresentable. |

## Real-world notes

- `Option` and `Result` appear in nearly every Rust signature — read them as "maybe a value" and "success or failure".
- `?` is the most common operator in real Rust code; error propagation is the default style.
- State-machine enums (orders, jobs, connections) turn "what state is this in?" into a compile-time-checked question.
- Avoid `unwrap()` in production paths — prefer `match`, `?`, or `unwrap_or`. Use `expect` when a panic truly can't happen, with a message explaining why.

## Run it

From the repository root:

```bash
cargo run -p enums_and_pattern_matching
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Add a variant.** Add `Message::Resize { width: u32, height: u32 }`
   to the enum. The compiler will point you at every `match` that needs a
   new arm — fix them all (give it a description in `describe()`).
2. **Meet the panic.** In `option_deep_dive()`, change `guaranteed` to
   `None` and watch `unwrap()` panic; read the message. Then try
   `.expect("my own message")` and finally `.unwrap_or(-1)`.
3. **Chain the `?`.** Write this function and test it with `("1", "2")`,
   `("1", "abc")`, and `("abc", "def")`:

   ```rust
   fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
       let x = a.parse::<i32>()?;
       let y = b.parse::<i32>()?;
       Ok(x + y)
   }
   ```

   With `("1", "abc")` the first `?` succeeds and the second fails — the
   function returns early with that error. With `("abc", "def")` the FIRST
   `?` fails and `b` is never parsed at all. That's short-circuiting:
   `?` = "match, and on `Err` return immediately".
4. **State machine guards.** In `real_world_order_flow()`, try paying a
   DELIVERED order and shipping a PENDING order — read the `Err` messages.
5. **Refunds.** Add a `Refunded { amount_cents: i64 }` variant to `Order`.
   The compiler will list every match to update. Implement a
   `refund(&mut self) -> Result<(), &'static str>` that only works from
   `Paid` or `Delivered`, and demo it.
6. **Drain and sum.** Using `while let Some(n) = stack.pop()`, sum the
   popped values instead of printing them (stack `[1, 2, 3]` → 6). Then
   try the same with a `Vec<String>` and `join`.

## What's next

Lesson 08: Option, Result, and error handling — combinators, custom error types, `?` chains, and a `main()` that returns `Result`.