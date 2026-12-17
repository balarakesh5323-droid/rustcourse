// ============================================================================
// Lesson 05 — Ownership, Borrowing & References
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p ownership
//
// This is THE lesson that makes Rust, Rust. Its memory-safety answer:
//
//   - OWNERSHIP: every value has exactly one owner; when the owner goes
//     out of scope, the value is freed. No garbage collector, no manual
//     free() — the compiler inserts cleanup automatically.
//   - MOVING: assigning or passing a heap value transfers ownership;
//     the original becomes unusable (use-after-free becomes a compile error).
//   - BORROWING: references (&T, &mut T) let you use a value WITHOUT
//     owning it — read-only, or read-write, but never both at once.
//
// The last two sections show how these rules look in real applications:
// a log-processing pipeline and an in-memory user store.
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::collections::HashMap;

fn main() {
    ownership_rules();
    copy_vs_move();
    functions_and_ownership();
    references_and_borrowing();
    real_world_logs();
    real_world_session_store();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// THE THREE OWNERSHIP RULES:
///
///   1. Each value has exactly ONE owner (a variable).
///   2. Ownerships can be MOVED (assigned, passed to functions, returned)
///      — but only one owner exists at a time.
///   3. When the owner goes out of scope, the value is DROPPED (freed).
///
/// The compiler enforces all three at compile time. There is no runtime
/// cost and no garbage collector.
fn ownership_rules() {
    println!("== Ownership rules ==");

    // Rule 1: `s` owns this String.
    let s = String::from("hello");

    // Rule 2: assigning MOVES ownership — `t` is now the owner, `s` is not.
    let t = s;
    // println!("{s}"); // compile error: use of moved value `s` (exercise 1)
    println!("t = {t}   <- ownership of \"hello\" was MOVED from s to t");

    // Rule 3: when the owner leaves scope, the value is dropped/freed.
    // Rust does this automatically at the closing brace:
    {
        let scoped = String::from("temp");
        println!("inside the block: scoped = {scoped}");
    } // <- `scoped` is DROPPED right here; its memory is freed

    println!("no garbage collector, no unsafe free() — the compiler does it\n");
}

/// Some types are `Copy`: they live entirely on the stack with a known,
/// small size (integers, floats, bool, char, and tuples of Copy types).
///
/// Assigning a Copy type COPIES the bits — the original stays valid.
/// Heap-owning types (String, Vec, HashMap...) are NOT Copy: assignment
/// moves ownership instead.
fn copy_vs_move() {
    println!("== Copy vs Move ==");

    let n = 5;
    let m = n; // COPY — not a move
    println!("n = {n}, m = {m} — both still perfectly usable");

    let flag = true;
    let flag2 = flag; // bool is Copy too
    println!("flag = {flag}, flag2 = {flag2}");

    let pair = (3, 'r'); // tuples of Copy types are Copy
    let pair2 = pair;
    println!("pair = {pair:?}, pair2 = {pair2:?} — no move happened");

    // Contrast: `let t = s;` in ownership_rules() MOVED the String.
    // Rule of thumb: small + stack-only -> copied; owns heap memory -> moved.
    println!();
}

/// Passing a value to a function can MOVE ownership into it — the caller
/// loses access. Returning moves ownership back out. This is by design:
/// the function may consume, transform, or destroy the value.
///
/// It's also why you'll constantly see `&str` / `&T` parameters in Rust
/// APIs: borrowing lets the CALLER keep ownership.
fn functions_and_ownership() {
    println!("== Functions and ownership ==");

    let s = String::from("take my lines");
    consume(s); // `s` is MOVED into the function...
    // println!("{s}"); // compile error: use of moved value — the callee owns it now

    let returned = give_back(); // ...and ownership moves back on return
    println!("give_back() returned: \"{returned}\"");

    // Need to keep using your value? CLONE it — an explicit, intentional
    // deep copy. Clones are never accidental; that's the point.
    let original = String::from("original");
    let copy = original.clone();
    println!("original = \"{original}\", clone = \"{copy}\" — both alive");

    println!();
}

fn consume(s: String) {
    println!("consume() received and now owns: \"{s}\"");
} // `s` is dropped when this function ends — memory freed automatically

fn give_back() -> String {
    let s = String::from("created inside, returned outside");
    s // no semicolon: this expression's ownership moves to the caller
}

/// REFERENCES let you use a value without owning it. That's BORROWING.
///
///   - `&T`  — immutable borrow: "look, don't touch". Any number may exist.
///   - `&mut T` — mutable borrow: "I need to change it". Exactly ONE may
///     exist, and NO immutable borrows may be alive at the same time.
///
/// THE TWO GOLDEN RULES (violations are compile errors, not crashes):
///   1. At any moment: either one &mut XOR any number of & — never both.
///   2. References may never outlive the value they point to (no dangling
///      references — the #1 cause of C/C++ memory bugs).
///
/// Note: you'll often see `&str` parameters instead of `&String`. Both are
/// borrows; `&str` (a view of the text) is more flexible than `&String`
/// (a borrow of the String struct). Strings get their own deep-dive later.
fn references_and_borrowing() {
    println!("== References and borrowing ==");

    let mut greeting = String::from("hello");

    // Immutable borrows: the function only READS. Caller keeps ownership.
    let len = length(&greeting);
    println!("greeting = \"{greeting}\", length = {len} (borrowed, not moved)");
    let len2 = length(&greeting); // a second & is fine while the first lives
    println!("borrowed again without asking: len = {len}, len2 = {len2}");

    // Mutable borrow: the function CHANGES the value in place. Still no
    // ownership transfer — `greeting` remains ours afterwards.
    make_excited(&mut greeting);
    println!("after make_excited(&mut greeting): \"{greeting}\"");

    // Golden rule 1 in action — uncomment and read the error (exercise 2):
    // let r1 = &greeting;      // immutable borrow...
    // let r2 = &mut greeting;  // ...plus a mutable borrow -> compile error
    // println!("{r1} {r2}");

    println!();
}

fn length(s: &String) -> usize {
    s.len() // s is a BORROW — the caller keeps ownership
} // the borrow ends when this function returns

fn make_excited(s: &mut String) {
    s.push_str("!!!"); // mutate through the reference...
    s.make_ascii_uppercase(); // ...in place, no new String needed
}

/// REAL-WORLD PATTERN 1 — a log-processing pipeline.
///
/// Real services do this constantly: read a batch of log lines, INSPECT
/// them without taking ownership, then MOVE the interesting ones into
/// long-term storage. Ownership makes "use a line after archiving it"
/// a compile error instead of a runtime bug.
///
/// The three steps mirror the three tools of this lesson:
///   step 1: borrow to read  (&Vec<String>)
///   step 2: borrow to change (&mut Vec<String>)
///   step 3: take ownership  (move each String where it belongs)
fn real_world_logs() {
    println!("== Real world: log pipeline ==");

    // Imagine these were read from a log file. The Vec OWNS every line.
    let mut lines = vec![
        String::from("INFO  service=api  latency=12ms"),
        String::from("ERROR service=auth reason=bad_password"),
        String::from("WARN  service=db   latency=850ms"),
        String::from("ERROR service=api  reason=timeout"),
    ];

    // STEP 1 — BORROW to read. The function only counts, so it takes
    // &Vec<String>: it borrows the whole batch and changes nothing.
    // (`lines` stays exactly where it is, still owned by us.)
    let error_count = count_containing(&lines, "ERROR");
    println!("step 1 (borrow & read):   {error_count} error lines found");

    // STEP 2 — BORROW mutably to change in place. Errors are escalated
    // to CRITICAL without moving or consuming anything.
    escalate_to_critical(&mut lines);
    println!("step 2 (borrow & mutate): escalated in place:");
    for line in &lines {
        println!("    {line}");
    }

    // STEP 3 — TAKE OWNERSHIP to archive. Iterating `lines` BY VALUE
    // consumes the Vec: each `line` is an OWNED String we may move
    // anywhere. Error lines move into the archive, the rest into `kept`.
    // After this loop, `lines` itself cannot be used at all.
    let mut archive: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        if line.starts_with("CRITICAL") {
            archive.push(line); // move into the archive
        } else {
            kept.push(line); // move into kept
        }
    }
    // println!("{lines:?}"); // would be a compile error: `lines` was consumed

    println!(
        "step 3 (take ownership): {} archived, {} kept",
        archive.len(),
        kept.len()
    );
    for line in &archive {
        println!("    archived: {line}");
    }

    println!();
}

/// (Idiomatic Rust often uses the slice `&[String]` here — same borrowing
/// idea, slices get their own lesson later. `&Vec<String>` reads fine.)
fn count_containing(lines: &Vec<String>, needle: &str) -> usize {
    let mut count = 0;
    for line in lines {
        // `line` is &String — a BORROW of each element, not a copy:
        if line.contains(needle) {
            count += 1;
        }
    }
    count
}

fn escalate_to_critical(lines: &mut Vec<String>) {
    for line in lines.iter_mut() {
        if line.starts_with("ERROR") {
            // `line` is &mut String — we may rebuild it in place.
            // (replace() allocates a fresh String; in a hot path you'd
            // mutate more surgically — the BORROW pattern is the point.)
            *line = line.replace("ERROR", "CRITICAL");
        }
    }
}

/// A quick taste of a struct — structs get their own full lesson later.
/// For now, just know: it bundles named fields into one value.
struct User {
    username: String,
    email: String,
    login_count: u32,
}

/// REAL-WORLD PATTERN 2 — an in-memory user/session store, exactly how
/// Rust web services, caches, and game servers manage shared state.
///
/// The HashMap OWNS everything it stores. Callers never take ownership
/// by accident:
///   - insert()  -> you HAND OVER ownership (the store becomes the owner)
///   - get()     -> you BORROW read-only  (Option<&User>)
///   - get_mut() -> you BORROW read-write (Option<&mut User>)
///   - remove()  -> ownership comes BACK to you (Option<User>)
fn real_world_session_store() {
    println!("== Real world: user store ==");

    let mut store: HashMap<String, User> = HashMap::new();

    // INSERT — hand over OWNERSHIP. The store now owns these values;
    // the variables below are moved-from and unusable afterwards.
    let alice = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        login_count: 0,
    };
    store.insert(String::from("alice"), alice);
    // `alice` was MOVED into the store — using it again is a compile error.

    let bob = User {
        username: String::from("bob"),
        email: String::from("bob@example.com"),
        login_count: 7,
    };
    store.insert(String::from("bob"), bob);

    // READ — BORROW. get() returns Option<&User>: a read-only reference
    // INTO the store. The store keeps owning; we just peek.
    // (`if let` = "match, but only for the Some case".)
    if let Some(user) = store.get("alice") {
        println!(
            "get(&\"alice\")  -> borrowed: {} <{}>, {} login(s)",
            user.username, user.email, user.login_count
        );
    }

    // UPDATE — BORROW MUTABLY. get_mut() gives &mut User: we can change
    // the stored value WITHOUT taking it out of the store.
    if let Some(user) = store.get_mut("alice") {
        user.login_count += 1; // mutate through the &mut borrow
        println!(
            "get_mut(&\"alice\") -> updated: alice now has {} login(s)",
            user.login_count
        );
    }

    // REMOVE — ownership comes BACK. remove() hands us an owned
    // Option<User>; the store forgets it and now WE own it.
    if let Some(user) = store.remove("bob") {
        println!(
            "remove(\"bob\")  -> we own it again: {} had {} login(s)",
            user.username, user.login_count
        );
    } // `user` is dropped here — the store no longer references it

    println!(
        "store size: {} — everything left is still owned by the store",
        store.len()
    );
    println!();
}
