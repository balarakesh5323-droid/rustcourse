---
id: macros-declarative-and-procedural
title: Macros — macro_rules! & Procedural Macros
shortDescription: "Declarative `macro_rules!` repetition, fragment specifiers, macro hygiene, and `proc-macro` derive, attribute, and function-like macros."
category: advanced-rust
difficulty: advanced
tags:
  - macros
  - macro_rules
  - proc-macro
  - derive
  - hygiene
aliases:
  - declarative macros
  - procedural macros
  - custom derive
prerequisites:
  - cargo-features-profiles-and-workspaces
  - traits-and-generics
related:
  - structs-and-methods
projects:
  - 33_macros_derive
  - 33_macros
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Macros
    url: https://doc.rust-lang.org/book/ch20-05-macros.html
  - title: The Little Book of Rust Macros
    url: https://veykril.github.io/tlborm/
---

## 1. What Is It?

**Quick Explanation:** Macros generate Rust syntax at compile time. **Declarative macros** (`macro_rules!`) match token patterns with repetition (`$(...)*`) and fragment specifiers (`expr`, `ident`, `ty`), while **procedural macros** (`proc-macro = true` crates) transform arbitrary `TokenStream` inputs for `#[derive(...)]`, `#[attribute]`, and `fn_like!(...)`.

**Deep Dive:** Unlike C preprocessor macros, Rust macros operate on parsed token trees with **macro hygiene**: local variables declared inside `macro_rules!` won't accidentally shadow or collide with caller variables. Procedural macros live in a dedicated `proc-macro = true` companion crate (`33_macros_derive`) and power `#[derive(Serialize)]`, `#[tokio::main]`, and `sqlx::query!`.

## 2. Why Does Rust Provide It?

Macros eliminate boilerplate (`#[derive(Debug, Clone, Serialize)]`), allow variadic syntax (`vec!`, `println!`, `string_map!`), and validate DSLs at compile time.

## 3. When Should I Use It?

- **`macro_rules!`:** Variadic constructors (`string_map!`), repetitive newtype boilerplate (`define_id!`), domain test assertions.
- **Procedural macros:** Trait derives (`#[derive(TypeName)]`), instrumentation attributes, compile-time checked SQL/routing macros.

## 4. When Should I Avoid It?

- Avoid writing a macro whenever a regular generic function, trait, or `const fn` solves the problem—macros increase compile times and complicate IDE diagnostics.

## 5. Basic Syntax

```rust
#[macro_export]
macro_rules! define_id {
    ($name:ident, $inner:ty) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub $inner);
    };
}
```

## 6. Detailed Syntax

- **Fragments:** `expr`, `ident`, `ty`, `pat`, `stmt`, `block`, `tt`.
- **Repetition:** `$( $k:expr => $v:expr ),* $(,)?` matches 0 or more comma-separated pairs with optional trailing comma.
- **Proc-macro kinds:** `#[proc_macro_derive(Name)]`, `#[proc_macro_attribute]`, `#[proc_macro]`.

## 7. Practical Examples

### [Repository Excerpt] Pure `proc_macro` Derive & `macro_rules!` (`lessons/33_macros_derive/src/lib.rs#L4-L26`, `33_macros/src/lib.rs#L8-L17`)

```rust
#[proc_macro_derive(TypeName)]
pub fn derive_type_name(input: TokenStream) -> TokenStream {
    let mut found_keyword = false;
    let mut type_ident = None;
    for tok in input {
        if let TokenTree::Ident(ident) = tok {
            let s = ident.to_string();
            if found_keyword {
                type_ident = Some(s);
                break;
            }
            if s == "struct" || s == "enum" {
                found_keyword = true;
            }
        }
    }
    let name = type_ident.expect("#[derive(TypeName)] only supports structs and enums");
    format!("impl TypeName for {name} {{ fn type_name(&self) -> &'static str {{ \"{name}\" }} }}")
        .parse()
        .expect("valid generated impl")
}
```

## 8. Line-by-Line Explanation

1. `proc-macro = true` in `Cargo.toml` marks `33_macros_derive` as a compiler plugin crate.
2. `TokenTree::Ident` scans tokens to extract the struct/enum identifier and emits a valid `TokenStream`.

## 9. Common Mistakes

- **Unqualified paths in `#[macro_export]` macros:** Inside `macro_rules!`, always write `::std::collections::BTreeMap` rather than assuming the caller imported `BTreeMap`.
- **Forgetting extra `{ ... }` inside `macro_rules!` arms:** Wrap multiple statements in `{{ ... }}` when the macro expands to a value expression.

## 10. Compiler Errors and Solutions

- **`cannot find macro in this scope`:** Export with `#[macro_export]` (which places it at crate root) or `pub use`.

## 11. Best Practices

- Prefer functions/generics first; reach for `macro_rules!` for repetitive syntax; use `proc_macro` (`syn` + `quote` in ecosystem crates) for AST introspection.
- Emit clear `compile_error!("...")` diagnostics on invalid macro inputs.

## 12. Performance Considerations

- Macros execute at compile time with zero runtime overhead, though heavy proc-macro crates add to build latency.

## 13. Security Considerations

- Do not inspect secret environment variables or perform network I/O inside proc macros; keep build-time expansion deterministic and offline-safe.

## 14. Production-Quality Usage

- **Beginner-friendly:** Copy-pasting newtype boilerplate everywhere.
- **Idiomatic:** Small hygienic `macro_rules!` helpers (`define_id!`, `::std::...` paths).
- **Production-ready:** Dedicated `proc-macro` workspace crate + `compile_error!` diagnostics + unit tests covering macro expansions.

## 15. Related Topics

- [Cargo Workspaces, Features & Build Profiles](/topics/cargo-features-profiles-and-workspaces)
- [Traits & Generics](/topics/traits-and-generics)

## 16. Official Rust Documentation

- [The Rust Book — Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [Rust Reference — Procedural Macros](https://doc.rust-lang.org/reference/procedural-macros.html)
