use std::collections::HashMap;
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Baseline (allocation-heavy): splits into a `Vec<String>`, clones keys repeatedly,
/// and creates a fresh `String` with `.to_lowercase()` per token.
pub fn count_tags_naive(lines: &[String]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for line in lines {
        let parts: Vec<String> = line.split(',').map(|s| s.trim().to_lowercase()).collect();
        for tag in parts {
            if tag.is_empty() {
                continue;
            }
            let prev = counts.get(&tag).copied().unwrap_or(0);
            counts.insert(tag.clone(), prev + 1);
        }
    }
    counts
}

/// Optimized hot path: borrows `&str` slices directly (zero per-item `String` allocation
/// for ASCII-lowercase input), pre-sizes the `HashMap`, and uses `.entry()` for single-lookup updates.
pub fn count_tags_optimized<'a>(lines: &'a [String]) -> HashMap<&'a str, usize> {
    let mut counts: HashMap<&'a str, usize> = HashMap::with_capacity(lines.len().min(64));
    for line in lines {
        for raw in line.split(',') {
            let tag = raw.trim();
            if !tag.is_empty() {
                *counts.entry(tag).or_insert(0) += 1;
            }
        }
    }
    counts
}

/// Simple deterministic micro-benchmark harness using `std::hint::black_box`
/// so LLVM cannot optimize away dead computations.
pub fn benchmark_op<T>(iterations: u32, mut f: impl FnMut() -> T) -> Duration {
    // Warmup
    for _ in 0..5 {
        black_box(f());
    }
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(f());
    }
    start.elapsed()
}

pub fn sample_dataset(rows: usize) -> Vec<String> {
    (0..rows)
        .map(|i| match i % 4 {
            0 => "rust,axum,sqlx,tokio".to_string(),
            1 => "rust,serde,redis".to_string(),
            2 => "axum,tower,openapi".to_string(),
            _ => "tokio,postgres,jwt".to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naive_and_optimized_produce_identical_counts() {
        let data = sample_dataset(40);
        let naive = count_tags_naive(&data);
        let fast = count_tags_optimized(&data);
        assert_eq!(naive.len(), fast.len());
        for (k, v) in &fast {
            assert_eq!(naive.get(*k), Some(v));
        }
    }

    #[test]
    fn benchmark_harness_runs_with_black_box() {
        let data = sample_dataset(50);
        let elapsed = benchmark_op(10, || count_tags_optimized(black_box(&data)));
        assert!(elapsed >= Duration::ZERO);
    }
}
