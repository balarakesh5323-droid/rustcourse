---
id: option-and-result-error-handling
title: Option<T>, Result<T, E> & Error Handling
shortDescription: Combinators (`.map`, `.and_then`, `.ok_or_else`, `.map_err`), custom error enums, `?` propagation, and avoiding `.unwrap()`.
category: types-and-data-structures
difficulty: intermediate
tags:
  - option
  - result
  - error-handling
  - question-mark
  - combinators
aliases:
  - Option vs Result
  - unwrap vs expect
  - how do I handle errors
  - how do I return Result
prerequisites:
  - enums-and-pattern-matching
related:
  - traits-and-generics
  - postgresql-and-sqlx-crud
projects:
  - 08_option_and_result
  - 19_axum_postgres_and_crud
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Error Handling
    url: https://doc.rust-lang.org/book/ch09-00-error-handling.html
  - title: std::result::Result
    url: https://doc.rust-lang.org/std/result/enum.Result.html
---

## 1. What Is It?

**Quick Explanation:** Rust has no exceptions. Absence is modeled with `Option<T>` (`Some(T)` | `None`), and recoverable failures are modeled with `Result<T, E>` (`Ok(T)` | `Err(E)`). The `?` operator returns errors early to callers while automatically converting error types via `From`.

**Deep Dive:** Explicit `Option` and `Result` return types make every fallible path visible in the function signature. You can transform values declaratively using combinators (`.map`, `.filter`, `.and_then`, `.ok_or_else`, `.map_err`) or propagate cleanly with `?` and `let-else`. Unrecoverable bugs use `panic!`, while expected runtime errors (missing rows, invalid JSON, network timeouts) flow through `Result`.

## 2. Why Does Rust Provide It?

Hidden exceptions cause unhandled crashes and subtle cleanup leaks. Modeling errors as values forces callers to acknowledge failure modes at compile time and integrates cleanly with RAII resource cleanup.

## 3. When Should I Use It?

- **`Option<T>`:** Lookups (`HashMap::get`, `Vec::get`, SQL `fetch_optional`), optional fields, optional filters.
- **`Result<T, E>`:** Parsing, I/O, SQL queries, HTTP handlers, validation, authentication.
- **`?` operator:** Propagating errors inside functions returning `Result` or `Option`, including `fn main() -> Result<(), E>`.

## 4. When Should I Avoid It?

- Avoid `.unwrap()` and `.expect()` on runtime user input, network I/O, DB queries, or mutexes in server handlers.
- Avoid swallowing root causes with `.map_err(|_| MyError::Simple)` when preserving the inner error aids debugging (as noted in Lesson 08 Exercise 4).

## 5. Basic Syntax

```rust
fn parse_port(raw: &str) -> Result<u16, ConfigError> {
    let port: u16 = raw
        .trim()
        .parse()
        .map_err(|_| ConfigError::InvalidPort(raw.to_string()))?;
    if port == 0 {
        return Err(ConfigError::InvalidPort("0".into()));
    }
    Ok(port)
}
```

## 6. Detailed Syntax

- **Option → Result:** `.ok_or(err)` (eager) vs `.ok_or_else(|| err)` (lazy—avoids allocating unless `None`).
- **Result → Option:** `.ok()` converts `Ok(v)` to `Some(v)` and discards `Err`.
- **Fallback values:** `.unwrap_or(default)` vs `.unwrap_or_else(|| compute())` (lazy).
- **Chaining fallible steps:** `.and_then(|x| next_fallible(x))`.

## 7. Practical Examples

### [Repository Excerpt] Config Parser Pipeline (`lessons/08_option_and_result/src/main.rs#L284-L299`)

```rust
let host = parts
    .next()
    .filter(|h| !h.is_empty())
    .ok_or_else(|| ConfigError::BadFormat(line.to_string()))?;

let port_str = parts
    .next()
    .ok_or_else(|| ConfigError::BadFormat(line.to_string()))?;

let port: u16 = port_str
    .parse::<u16>()
    .map_err(|_| ConfigError::InvalidPort(port_str.to_string()))?;
```

### [Repository Excerpt] `AppError` in Axum + SQLx (`lessons/19_axum_postgres_and_crud/src/main.rs#L752-L786`)

```rust
enum AppError {
    NotFound(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}
```

## 8. Line-by-Line Explanation

1. `.filter(|h| !h.is_empty())` — Turns `Some("")` into `None`, unifying missing and blank host checks.
2. `.ok_or_else(|| ConfigError::BadFormat(...))?` — Allocates the error `String` *only* if `None`, then returns `Err` immediately.
3. `.map_err(|_| ...)?` — Converts standard library `ParseIntError` into domain `ConfigError` before propagating.

## 9. Common Mistakes

- **Silent trailing segments (`08_option_and_result/src/main.rs:303`):** `parse_config` stops after reading 3 fields without checking `parts.next().is_none()`, silently accepting `"host:80:true:extra"`.
- **`.expect()` in request handlers (observed in Lesson 22):** Calling `.expect("db query")` panics the Tokio handler task on DB errors instead of returning HTTP 500 via `?`.
- **Missing `Display` / `std::error::Error`:** Lesson 08 uses a custom `describe()` method; once traits are known (Lesson 10+), always implement `fmt::Display` and `std::error::Error`.

## 10. Compiler Errors and Solutions

- **`E0277: `?` couldn't convert the error`**: Implement `From<SourceErr> for MyError` or use `.map_err(...)`.
- **`E0308: expected Result<_, _>, found ()`**: Remove the trailing `;` after `Ok(())`.

## 11. Best Practices

- Implement `Debug`, `fmt::Display`, `std::error::Error`, and `From<DependencyErr>` on domain error enums (or use `thiserror` in large crates).
- Use `.ok_or_else(|| ...)` and `.unwrap_or_else(|| ...)` whenever constructing the fallback allocates.

## 12. Performance Considerations

- Zero-cost on the happy path; `?` compiles to a simple branch check.
- `ok_or_else` avoids eager `String` allocation on `Some` / `Ok` paths.

## 13. Security Considerations

- Never reflect raw internal `sqlx::Error`, `redis::RedisError`, or `aws_sdk_s3::SdkError` details to HTTP clients—log internally and return generic 500 messages.

## 14. Production-Quality Usage

- **Beginner-friendly:** `let port: u16 = raw.parse().unwrap();`
- **Idiomatic:** `let port: u16 = raw.parse().map_err(|_| ConfigError::InvalidPort)?;`
- **Production-ready:** Typed `AppError` implementing `Display + Error + From<...> + IntoResponse`, preserving source errors in internal logs while returning sanitized HTTP status + JSON payloads.

## 15. Related Topics

- [Traits & Generics](/topics/traits-and-generics)
- [PostgreSQL & SQLx CRUD](/topics/postgresql-and-sqlx-crud)

## 16. Official Rust Documentation

- [The Rust Book — Recoverable Errors with `Result`](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Rust Standard Library — `Option`](https://doc.rust-lang.org/std/option/enum.Option.html)
