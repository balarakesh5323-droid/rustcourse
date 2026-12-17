# Lesson 36 — Rust Testing Fundamentals

Unit tests (`#[cfg(test)]`), external integration tests (`tests/*.rs`), testing private functions vs public APIs, custom assertions, `Result`-returning tests, `#[should_panic(expected = "...")]`, RAII setup/teardown fixtures, and selective test execution.

## Test Organization & Commands

| Pattern | Location / Command | Purpose |
|---|---|---|
| Unit tests | `src/*.rs` inside `#[cfg(test)] mod tests` | Fast tests with `use super::*;` access to private helpers |
| Integration tests | `tests/*.rs` | Compiles as external crate; tests only public API |
| Run specific test | `cargo test -p testing_fundamentals solvency` | Filter tests by substring |
| Run integration file | `cargo test -p testing_fundamentals --test ledger_integration` | Target one integration suite |
| Run ignored tests | `cargo test -p testing_fundamentals -- --ignored` | Run slow/expensive suites explicitly |
| Show stdout | `cargo test -p testing_fundamentals -- --nocapture` | Print `println!` output on passing tests |

> **Practical Note:** An external integration suite (`tests/store_integration.rs`) was also added to `lessons/11_modules_and_crates`.

## Good Practices vs Bad Practices

- **Good:** Use RAII `Drop` guards (`TempDirFixture`) so temp files/resources always clean up even when an assertion fails; use `#[should_panic(expected = "...")]` so panics fail unless the expected message matches.
- **Bad:** Hardcoding shared temp paths across parallel tests (Cargo runs tests concurrently across threads—always include PID/unique test names!).

## Exercises

1. Run `cargo test -p modules_and_crates --test store_integration`.
2. Add a `transfer(&mut self, from: &str, to: &str, cents: u64)` method to `Ledger` with both unit tests and an integration test.

## Official Documentation

- [The Rust Book — Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Cargo Book — Package Layout (`tests/`)](https://doc.rust-lang.org/cargo/guide/project-layout.html)
