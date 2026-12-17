# Lesson 35 — Rust Standard Library Deep Dive

Practical tour of `std::path`, `std::fs`, `std::io::{BufReader, BufRead}`, `std::time::{Instant, Duration}`, `std::sync::OnceLock`, `std::process::Command`, and `std::env`.

## Concepts Covered

- **Buffered I/O (`BufReader`):** Reads files line-by-line without loading multi-GB files into memory.
- **Safe subprocesses (`std::process::Command`):** Passes arguments directly (`Command::new("cargo").arg("--version")`) without invoking a shell—immune to command injection.
- **Lazy initialization (`OnceLock`):** Thread-safe one-time configuration caching.

## Exercises

1. Add recursive directory walking to `list_files_with_ext` using a stack (`Vec<PathBuf>`).
2. Add a `--json` flag parsed from `std::env::args()` that prints `FileStats` cleanly.

## Official Documentation

- [Rust Standard Library (`std`)](https://doc.rust-lang.org/std/index.html)
- [Rust Standard Library — `std::process::Command`](https://doc.rust-lang.org/std/process/struct.Command.html)
