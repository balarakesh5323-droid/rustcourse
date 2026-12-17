# Lesson 40 — Performance and Benchmarking

Measuring before optimizing (`std::hint::black_box`, `Instant`, Criterion), eliminating hot-path allocations (`&str` slices vs `Vec<String>` + `.clone()`), pre-sizing collections (`with_capacity`), release-mode optimization (`--release`), and identifying CPU vs I/O bottlenecks.

## Criterion Setup (Production Microbenchmarks)

In real crates, add `criterion` under `[dev-dependencies]` and configure `[[bench]] harness = false`:

```toml
[dev-dependencies]
criterion = "0.5"

[[bench]]
name = "tag_bench"
harness = false
```

Run benchmarks exclusively in release mode: `cargo bench` or `cargo run -p performance_and_benchmarking --release`.

## Good Practices vs Bad Practices

- **Good:** Measure first with `--release`, wrap inputs/outputs in `std::hint::black_box`, borrow `&str`/`&[T]`, pre-size `Vec`/`HashMap` via `with_capacity`, and use `HashMap::entry`.
- **Bad:** Micro-optimizing debug builds (`dev` profile has no LLVM optimization!) or cloning `String`s inside tight parsing loops.

## Official Documentation

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Criterion.rs User Guide](https://bheisler.github.io/criterion.rs/book/)
