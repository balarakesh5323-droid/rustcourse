use std::hint::black_box;
use performance_and_benchmarking::{benchmark_op, count_tags_naive, count_tags_optimized, sample_dataset};

fn main() {
    println!("== Lesson 40: Performance & Benchmarking ==");
    let data = sample_dataset(1_000);
    let iterations = 50;

    let naive_time = benchmark_op(iterations, || count_tags_naive(black_box(&data)));
    let fast_time = benchmark_op(iterations, || count_tags_optimized(black_box(&data)));

    println!("Naive (alloc + clone)    : {:?} ({iterations} iters)", naive_time);
    println!("Optimized (zero-copy)    : {:?} ({iterations} iters)", fast_time);
    println!("Note: Run with `--release` for true benchmark measurements!");
    println!("  cargo run -p performance_and_benchmarking --release");
}
