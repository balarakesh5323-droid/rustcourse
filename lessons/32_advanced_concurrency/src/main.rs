use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use advanced_concurrency::ThreadPool;

fn main() {
    println!("== Lesson 32: Advanced Concurrency & ThreadPool ==");
    let sum = Arc::new(AtomicUsize::new(0));
    let pool = ThreadPool::new(4).expect("spawn pool");
    for i in 1..=10 {
        let s = Arc::clone(&sum);
        pool.execute(move || {
            s.fetch_add(i, Ordering::Relaxed);
        })
        .expect("enqueue job");
    }
    drop(pool);
    println!("Processed 1..=10 in parallel -> sum = {}", sum.load(Ordering::SeqCst));
}
