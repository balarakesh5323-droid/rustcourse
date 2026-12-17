---
id: testing-fundamentals-and-fixtures
title: Rust Testing Fundamentals, Integration Tests & Fixtures
shortDescription: "Unit tests (`#[cfg(test)]`), external `tests/*.rs` integration suites, RAII `Drop` fixtures, `#[should_panic]`, `#[ignore]`, and test filtering."
category: advanced-rust
difficulty: intermediate
tags:
  - testing
  - unit-tests
  - integration-tests
  - fixtures
  - raii
aliases:
  - integration tests
  - test fixtures
  - should_panic
prerequisites:
  - modules-crates-and-workspaces
  - option-and-result-error-handling
related:
  - advanced-testing-doctests-and-mocks
projects:
  - 11_modules_and_crates
  - 36_testing_fundamentals
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Writing Automated Tests
    url: https://doc.rust-lang.org/book/ch11-00-testing.html
  - title: The Cargo Book - Package Layout
    url: https://doc.rust-lang.org/cargo/guide/project-layout.html
---

## 1. What Is It?

**Quick Explanation:** Rust has built-in test support via `cargo test`: inline `#[cfg(test)] mod tests` for unit tests (including private helpers), external `tests/*.rs` files for black-box integration tests, `Result<(), E>` test signatures, `#[should_panic(expected = "...")]`, and RAII `Drop` fixtures for guaranteed teardown.

**Deep Dive:** Each file in `tests/*.rs` compiles as an independent crate importing only the public `pub` API of your library crate (`src/lib.rs`). Running tests in parallel by default means shared state or hardcoded temp paths cause flakiness—use unique per-process/per-test temp directories wrapped in a `Drop` guard so cleanup executes even on assertion failure.

## 2. Why Does Rust Provide It?

First-class test tooling with zero external runner setup encourages small, fast regression suites right next to production code while validating public crate ergonomics separately.

## 3. When Should I Use It?

- **Unit tests (`#[cfg(test)]`):** Pure domain logic, parsers, private edge-case helpers (`normalize_account`).
- **Integration tests (`tests/*.rs`):** Multi-module workflows (`modules_and_crates::TaskStore` + `report`) and HTTP/DB boundaries.
- **RAII fixtures:** Temp files, ports, or test records that must be cleaned up even on panic.

## 4. When Should I Avoid It?

- Avoid `#[should_panic]` without `expected = "..."`—without `expected`, *any* panic (even an unrelated `unwrap()`) passes the test!

## 5. Basic Syntax

```rust
#[test]
fn test_returning_result() -> Result<(), LedgerError> {
    let mut ledger = Ledger::new();
    ledger.deposit("alice", 500)?;
    assert_eq!(ledger.balance("alice"), Some(500));
    Ok(())
}
```

## 6. Detailed Syntax

- **Selective runs:** `cargo test filter_name`, `--test integration_file`, `-- --ignored`, `-- --nocapture`.

## 7. Practical Examples

### [Repository Excerpt] RAII Teardown Fixture (`lessons/36_testing_fundamentals/src/lib.rs#L68-L87`)

```rust
struct TempDirFixture {
    path: PathBuf,
}

impl Drop for TempDirFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}
```

## 8. Line-by-Line Explanation

1. `impl Drop for TempDirFixture` — Rust guarantees `drop()` runs when `fixture` leaves scope, even if an `assert_eq!` panics mid-test.

## 9. Common Mistakes

- **Non-unique temp directory names:** Parallel tests clobber each other unless PID/test-specific suffixes are used.

## 10. Compiler Errors and Solutions

- **`tests/*.rs` cannot import crate items:** Integration tests require a `src/lib.rs` target (pure binary-only crates cannot be imported by `tests/`).

## 11. Best Practices

- Keep domain code in `src/lib.rs` so both unit and integration tests can exercise it.
- Always pair `#[should_panic]` with `expected = "..."`.

## 12. Performance Considerations

- Put heavy stress suites behind `#[ignore = "reason"]` so normal `cargo test` runs stay sub-second.

## 13. Security Considerations

- Never test against shared production credentials or hardcode real secrets inside test fixtures.

## 14. Production-Quality Usage

- **Beginner-friendly:** `#[test] fn it_works() { ... }` in `main.rs`.
- **Idiomatic:** `src/lib.rs` unit tests + `tests/*.rs` integration suites + `Result` tests.
- **Production-ready:** RAII `Drop` fixtures, custom assertion helpers, `#[should_panic(expected = "...")]`, and isolated parallel-safe state.

## 15. Related Topics

- [Advanced Testing — Doctests, Property Checks & Mocks](/topics/advanced-testing-doctests-and-mocks)
- [Modules, Crates & Workspaces](/topics/modules-crates-and-workspaces)

## 16. Official Rust Documentation

- [The Rust Book — Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Rust Reference — Test Attributes](https://doc.rust-lang.org/reference/attributes/testing.html)
