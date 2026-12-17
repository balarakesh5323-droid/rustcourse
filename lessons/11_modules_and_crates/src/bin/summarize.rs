//! bin/summarize.rs — a SECOND BINARY in the same package.
//!
//!     cargo run -p modules_and_crates --bin summarize
//!
//! Every binary in a package automatically depends on the package's
//! LIBRARY — that's why lib + bin is the canonical project shape:
//! one library, many entry points (CLI, server, codegen, scripts...).
//! From a binary's point of view, the lib is just another crate:
//! `use modules_and_crates::...` — the same import you'd write in
//! ANY OTHER project.

use modules_and_crates::{Priority, Task, TaskStore, report};

fn main() {
    let mut store = TaskStore::new();
    store.add(Task::new("ship it", Priority::High));
    store.add(Task::new("celebrate", Priority::Low));
    store.complete(0); // validates internally — a bad index returns false

    println!("summarize: {}", report::summary(&store));
    println!("breakdown: {}", report::by_priority(&store));
}
