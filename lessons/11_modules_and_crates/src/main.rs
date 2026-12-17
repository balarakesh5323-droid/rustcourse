// ============================================================================
// Lesson 11 — Modules, Crates, and Project Organization
// ============================================================================
//
// Run this lesson from the workspace root:
//
//     cargo run -p modules_and_crates
//     cargo run -p modules_and_crates --bin summarize   # a second binary!
//     cargo test  -p modules_and_crates                 # unit tests in store.rs
//
// Every other lesson lived in ONE file. Real projects don't. This lesson
// is a working multi-file crate — a small task tracker:
//
//     src/
//     ├── main.rs           <- you are here: the DEFAULT binary (thin wiring)
//     ├── lib.rs            <- library crate root: modules + re-exports
//     ├── domain.rs         <- innermost layer: Task, Priority (imports nothing)
//     ├── store.rs          <- middle layer: TaskStore (+ unit tests)
//     ├── report.rs         <- outer layer: formatting functions
//     └── bin/
//         └── summarize.rs  <- a SECOND binary in the same package
//
// Concepts covered:
//   - mod / file modules: how the compiler finds code across files
//   - pub: private by default; the public face = methods + re-exports
//   - use, crate::, super:: paths — and the privacy errors they surface
//   - lib + bin packages: reusable logic vs thin entry points
//   - architecture: dependencies point INWARD (domain knows nothing)
//   - build patterns: multiple binaries, --release, workspaces, cargo test
//
// Reading order: inside out — domain.rs -> store.rs -> report.rs ->
// lib.rs -> main.rs — the way dependencies flow.
// ============================================================================

use modules_and_crates::{Priority, Task, TaskStore, report};
// use modules_and_crates::domain::Task; // error: module `domain` is private (exercise)

fn main() {
    the_app();
    boundaries_and_privacy();
    crate_anatomy();
    architecture();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// THE APP — main only WIRES: build the store, feed it data through the
/// public API, hand it to the reporter. Notice what's ABSENT: task logic,
/// formatting, storage details — all behind module boundaries.
fn the_app() {
    println!("== The app: wired, not implemented, here ==");

    let mut store = TaskStore::new();

    store.add(Task::new("write lesson 11", Priority::High));
    store.add(Task::new("water the plants", Priority::Low));
    store.add(Task::new("review the PR", Priority::Medium));

    // complete validates: bad index -> false, never a panic:
    if store.complete(0) {
        println!("completed task 0");
    } else {
        println!("nothing at index 0");
    }

    // Rendering lives in report.rs — main just calls it:
    println!("{}", report::summary(&store));
    if let Some(task) = store.get(0) {
        println!("first task: {}", report::task_line(task));
    }

    println!();
}

/// BOUNDARIES — private by default. The commented lines are probes:
/// uncomment ONE at a time, read the error, comment back.
fn boundaries_and_privacy() {
    println!("== Module boundaries and privacy ==");

    let task = Task::new("privacy probe", Priority::Low);
    println!(
        "public API works:  \"{}\" ({:?})",
        task.title(),
        task.priority()
    );

    // (a) private FIELDS — the default in Rust. Uncomment and read:
    // println!("{}", task.title);
    // -> error[E0616]: field `title` is private

    // (b) the store's internals are sealed too — only `add` gets in:
    // let mut store = TaskStore::new();
    // store.tasks.push(Task::new("sneaky", Priority::Low));
    // -> error: field `tasks` is private — go through store.add()

    // (c) private MODULE — domain/store don't exist outside the crate;
    //     only lib.rs's re-exports escape (see the top of this file):
    // let t: modules_and_crates::domain::Task = Task::new("x", Priority::Low);
    // -> error: module `domain` is private

    println!();
}

/// CRATE ANATOMY + BUILD PATTERNS — what Cargo builds from this one package.
fn crate_anatomy() {
    println!("== Crate anatomy and build patterns ==");

    println!("This ONE package produces THREE artifacts:");
    println!("  1. library  src/lib.rs            -> the reusable logic");
    println!("  2. binary   src/main.rs           -> cargo run -p modules_and_crates");
    println!(
        "  3. binary   src/bin/summarize.rs  -> cargo run -p modules_and_crates --bin summarize"
    );
    println!();
    println!("Build patterns worth knowing:");
    println!("  - lib + bin: logic in the lib (reusable, testable), entry points thin");
    println!("  - profiles:  cargo build vs cargo build --release (target/release/, optimized)");
    println!("  - workspaces: THIS TUTORIAL is one — the root Cargo.toml lists every");
    println!("    lesson as a member: one build graph, many packages");
    println!("  - cargo test: unit tests live in each module (see store.rs)");
    println!();
}

/// ARCHITECTURE — the dependency rule: imports point INWARD.
fn architecture() {
    println!("== Architecture: dependencies point inward ==");

    println!("  main.rs / bin/      (wiring + I/O — knows everything)");
    println!("      |  v");
    println!("  report.rs           (presentation — knows domain)");
    println!("      |  v");
    println!("  store.rs            (logic/storage — knows domain)");
    println!("      |  v");
    println!("  domain.rs           (types — imports NOTHING)");
    println!();
    println!("Open domain.rs: zero `use` statements. That's the rule — inner");
    println!("layers never import outer ones. The payoff:");
    println!("  - swap Vec for a database: only store.rs changes");
    println!("  - test report() with hand-made data — no I/O, no store needed");
    println!("  - the same lib powers a CLI, a web server, or the tests");
    println!();
}
