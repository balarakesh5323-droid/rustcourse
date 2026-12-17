# Lesson 39 — Error Handling Architecture

Covers `thiserror` (`#[derive(Error)]`, `#[from]`, `#[source]`, `#[error(transparent)]`), domain errors vs application errors, `Error::source()` chain inspection, `ContextExt` (`anyhow`-style context wrapping), and preventing information leakage in HTTP 500 responses.

## Architecture Pattern

1. **Domain Layer (`DomainError`):** Expressive, HTTP-agnostic enum (`Validation`, `NotFound`, `Conflict`).
2. **Infrastructure Context (`ContextExt` / `anyhow::Context`):** Attaches operational context (`"loading tenant config"`) without losing the underlying driver error via `source()`.
3. **Transport Boundary (`AppError -> IntoResponse`):** Logs full `format_error_chain` internally and returns sanitized public messages + error codes to clients.

## Good Practices vs Bad Practices

- **Good:** Use `thiserror` for structured library/domain errors and `anyhow` (or `ContextError`) at binary/application boundaries where context chains aid debugging.
- **Bad:** Returning `err.to_string()` on 500 errors (leaks DB schemas, hostnames, or credentials!).

## Official Documentation

- [`thiserror` Crate Docs](https://docs.rs/thiserror/latest/thiserror/)
- [`anyhow` Crate Docs](https://docs.rs/anyhow/latest/anyhow/)
- [Rust Standard Library — `std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html)
