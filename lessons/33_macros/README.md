# Lesson 33 — Macros in Rust

Covers declarative macros (`macro_rules!`, repetition `$(...)*`, fragment specifiers `expr`/`ident`/`ty`, macro hygiene) and procedural macros (`#[proc_macro_derive]`, `#[proc_macro_attribute]`, `#[proc_macro]`).

## Concepts Covered

- **Declarative `macro_rules!`:** Pattern-based syntax expansion (`string_map!`, `define_id!`) with automatic variable hygiene.
- **Procedural macros (`33_macros_derive`):** Compile-time `TokenStream -> TokenStream` transformation in a `proc-macro = true` crate (`#[derive(TypeName)]`, `#[audit_log]`, `ident_str!`).
- **Macros vs Generics:** Prefer generics and traits for type-parameterized logic; use macros only for variadic syntax, boilerplate trait derives, or compile-time DSL validation.

## Exercises

1. Extend `#[derive(TypeName)]` to support generic structs (e.g., `struct Wrapper<T>`).
2. Write a `macro_rules! vec_strs!` macro creating `Vec<String>` from arbitrary string literals.

## Official Documentation

- [The Rust Book — Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [The Little Book of Rust Macros](https://veykril.github.io/tlborm/)
