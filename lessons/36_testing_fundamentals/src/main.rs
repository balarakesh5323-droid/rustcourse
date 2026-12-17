use testing_fundamentals::Ledger;

fn main() {
    println!("== Lesson 36: Rust Testing Fundamentals ==");
    let mut ledger = Ledger::new();
    let _ = ledger.deposit("Alice", 1_500);
    let _ = ledger.withdraw("alice", 400);
    println!("Alice balance: {:?} cents", ledger.balance("alice"));
    println!("Run unit + integration tests: cargo test -p testing_fundamentals");
    println!("Run ignored stress tests    : cargo test -p testing_fundamentals -- --ignored");
}
