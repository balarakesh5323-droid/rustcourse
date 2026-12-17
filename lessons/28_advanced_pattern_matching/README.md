# Lesson 28 — Advanced Pattern Matching and Destructuring

Covers `let...else`, `matches!`, slice patterns (`[head, tail @ ..]`), refutable vs irrefutable patterns, nested destructuring, match ergonomics, and `#[non_exhaustive]`. *(Builds on basic `match`, `if let`, and `while let` in Lessons 04 & 07.)*

## Concepts Covered

- **Irrefutable vs refutable patterns:** `let (a, b) = pair;` always matches (irrefutable); `let [verb, args @ ..] = slice else { return ...; };` handles refutable patterns with diverging `else`.
- **`matches!` macro:** `matches!(cmd, Command::Set { .. } | Command::Delete { .. })` returns a concise `bool`.
- **Slice patterns + `@` range bindings:** Match fixed-length arities (`["SET", k, v, ttl]`) and range-validated integers (`let Ok(ttl @ 1..=86_400) = ...`).
- **`#[non_exhaustive]`:** Allows libraries to add future error variants without breaking downstream `match` arms.

## Exercises

1. Add an `EXPIRE <key> <ttl>` variant to `Command` and parse it with `let...else`.
2. Add support for `MGET <k1> [k2...]` using `[first, rest @ ..]`.

## Official Documentation

- [The Rust Book — Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [Rust Reference — `let-else` Statements](https://doc.rust-lang.org/reference/statements.html#let-statements)
