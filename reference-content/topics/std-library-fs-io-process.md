---
id: std-library-fs-io-process
title: Standard Library — fs, path, BufReader, time, env & process
shortDescription: "Practical tour of `std::path::Path`, `std::fs`, buffered `io::BufReader`, `Instant`/`Duration`, `OnceLock`, `env`, and shell-safe `process::Command`."
category: rust-fundamentals
difficulty: intermediate
tags:
  - std
  - fs
  - path
  - io
  - process
  - time
  - env
aliases:
  - standard library
  - BufReader
  - Command
prerequisites:
  - option-and-result-error-handling
  - collections-vec-string-hashmap
related:
  - cargo-features-profiles-and-workspaces
projects:
  - 35_std_deep_dive
lastUpdated: "2026-12-17"
officialDocs:
  - title: Rust Standard Library (std)
    url: https://doc.rust-lang.org/std/index.html
  - title: std::process::Command
    url: https://doc.rust-lang.org/std/process/struct.Command.html
---

## 1. What Is It?

**Quick Explanation:** Rust's `std` provides cross-platform abstractions for paths (`Path` / `PathBuf`), filesystem metadata and directories (`std::fs`), buffered streaming (`BufReader` / `BufWriter`), monotonic timing (`Instant`), environment variables (`std::env`), lazy statics (`OnceLock`), and subprocesses (`std::process::Command`).

**Deep Dive:** `Path` is to `PathBuf` what `&str` is to `String` (borrowed OS path slice vs owned buffer). Passing arguments via `Command::new("cargo").arg("--version")` bypasses OS shell interpolation entirely, preventing shell injection, while `BufReader::lines()` processes multi-GB files in constant memory.

## 2. Why Does Rust Provide It?

Cross-platform Windows/Linux path handling (`Path::join`), shell-free subprocesses, and buffered I/O allow writing production CLI and system utilities with zero external dependencies.

## 3. When Should I Use It?

- **`Path` / `PathBuf`:** Never concatenate paths with `format!("{dir}/{file}")`—use `dir.join(file)`.
- **`BufReader` / `BufWriter`:** Reading/writing files line-by-line or in chunks.
- **`Instant`:** Measuring elapsed durations monotonically (unlike `SystemTime`, `Instant` never jumps backward on NTP clock adjustments).

## 4. When Should I Avoid It?

- Avoid calling blocking `std::fs` or `std::process::Command` directly inside async Tokio tasks for heavy workloads—use `tokio::fs` / `tokio::process` or `spawn_blocking`.

## 5. Basic Syntax

```rust
let reader = std::io::BufReader::new(std::fs::File::open(path)?);
let out = std::process::Command::new("cargo").arg("--version").output()?;
```

## 6. Detailed Syntax

- **Environment & lazy init:** `OnceLock::get_or_init(|| std::env::var("KEY").unwrap_or_default())`.
- **Safe directory listing:** `fs::read_dir(dir)` yields `io::Result<DirEntry>`.

## 7. Practical Examples

### [Repository Excerpt] Buffered File Inspection & Shell-Safe `Command` (`lessons/35_std_deep_dive/src/lib.rs#L22-L63`)

```rust
pub fn inspect_file(path: &Path) -> io::Result<FileStats> {
    let start = Instant::now();
    let meta = fs::metadata(path)?;
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut lines = 0usize;
    for line in reader.lines() {
        let _ = line?;
        lines += 1;
    }
    Ok(FileStats {
        path: path.display().to_string(),
        lines,
        bytes: meta.len(),
        elapsed: start.elapsed(),
    })
}
```

## 8. Line-by-Line Explanation

1. `Instant::now()` — Captures monotonic start timestamp for `start.elapsed()`.
2. `BufReader::new(file).lines()` — Streams UTF-8 lines incrementally without loading the whole file into a `String`.

## 9. Common Mistakes

- **Invoking `sh -c` / `cmd /C` with user strings:** Introduces command injection; pass program + `.arg(...)` directly.
- **Using `SystemTime` for timeouts/benchmarks:** Clock skew breaks elapsed math; always use `Instant`.

## 10. Compiler Errors and Solutions

- **`Path` cannot be formatted directly with `{path}`**: Use `path.display()`.

## 11. Best Practices

- Accept `&Path` (or `impl AsRef<Path>`) in file utility functions.
- Always propagate `io::Result<T>` via `?`.

## 12. Performance Considerations

- `BufReader` / `BufWriter` batch small reads/writes into 8 KiB OS syscalls, dramatically speeding up line-by-line I/O.

## 13. Security Considerations

- Validate/canonicalize untrusted relative paths against a base root to prevent `../` path traversal, and never invoke shells with untrusted arguments.

## 14. Production-Quality Usage

- **Beginner-friendly:** `fs::read_to_string(path).unwrap()`.
- **Idiomatic:** `&Path` parameters + `BufReader` + `io::Result<T>`.
- **Production-ready:** Streaming `BufReader`, monotonic `Instant`, `OnceLock` env caching, direct `Command::arg` invocation, and temp-dir isolated unit tests.

## 15. Related Topics

- [Option & Result Error Handling](/topics/option-and-result-error-handling)
- [Cargo Workspaces, Features & Build Profiles](/topics/cargo-features-profiles-and-workspaces)

## 16. Official Rust Documentation

- [Rust Standard Library — `std::fs`](https://doc.rust-lang.org/std/fs/index.html)
- [Rust Standard Library — `std::path::Path`](https://doc.rust-lang.org/std/path/struct.Path.html)
