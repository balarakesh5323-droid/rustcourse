use std::sync::Arc;
use advanced_testing::{InMemoryOrderRepo, apply_discount_cents, build_api};

#[tokio::main]
async fn main() {
    println!("== Lesson 37: Advanced Testing ==");
    println!("Sample discount (10_000 @ 20%): {}", apply_discount_cents(10_000, 20));
    let repo = Arc::new(InMemoryOrderRepo::default());
    let _app = build_api(repo);
    println!("Run unit, doctest, and async Axum integration suites via:");
    println!("  cargo test -p advanced_testing");
}
