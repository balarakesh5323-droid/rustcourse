// ============================================================================
// Lesson 14 — Smart Pointers: Box, Rc, and RefCell
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p smart_pointers
//
// Everything so far: values OWN their data (Lesson 05), references BORROW
// it (05/13), closures CAPTURE it (12). This lesson adds a third way to
// hold data — SMART POINTERS: structs that own what they point to and
// implement `Deref`, so `*` and method calls just work.
//
//   - Box<T>         — own data on the heap; fixed size for recursive types
//   - Deref / Drop   — the two traits that make a pointer "smart"
//                      (built by hand: MyBox)
//   - Rc<T>          — reference counting: many owners, one value
//   - RefCell<T>     — interior mutability: Lesson 05's golden rule 1,
//                      checked at RUNTIME
//   - Rc<RefCell<T>> — THE idiom for shared, mutable state
//   - Capstone: shared counters via `move` closures (Lesson 12 callback)
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

use List::{Cons, Nil};

fn main() {
    why_smart_pointers();
    box_basics();
    recursive_types();
    anatomy_of_a_smart_pointer();
    rc_shared_ownership();
    refcell_interior_mutability();
    rc_refcell_together();
    capstone_shared_counter();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// WHY SMART POINTERS — every value so far was owned INLINE (stack) and
/// borrowed by reference. Three jobs need a third option:
///
///   1. RECURSIVE TYPES — an enum that contains itself has infinite size
///      inline; a Box makes it one pointer wide.
///   2. SHARED OWNERSHIP — Lesson 05 said ONE owner per value. Sometimes
///      several parts of a program must own the same value: Rc<T>.
///   3. INTERIOR MUTABILITY — sometimes you must mutate through a shared
///      (&) reference: RefCell<T> moves the borrow check to runtime.
///
/// Unlike references (Lessons 05/13), smart pointers OWN what they point
/// to — no lifetime parameters anywhere.
fn why_smart_pointers() {
    println!("== Why smart pointers ==");

    println!("  Box<T>       — own data on the heap; fixed size for recursive types");
    println!("  Rc<T>        — many owners, one value (single-threaded)");
    println!("  RefCell<T>   — mutate through shared references; checks at runtime");
    println!();
    println!("All three OWN their contents — no lifetimes in sight. Lesson 13's");
    println!("grammar was about BORROWING; these are about OWNING differently.");

    println!();
}

/// BOX BASICS — Box<T> puts a value on the HEAP and owns it there.
/// Reach for it when:
///
///   1. the value is big or its size isn't known at compile time — the
///      stack only holds one pointer;
///   2. you need a recursive type (next section) — a Box has a known,
///      fixed size no matter what it points to.
///
/// (You wouldn't normally Box an i32 — the example below is about the
/// mechanics, not the need.)
fn box_basics() {
    println!("== Box<T>: owning data on the heap ==");

    let b = Box::new(5);
    println!("boxed: {}", *b); // `*b` derefs the box — the i32 comes back

    // Box IS the owner now: when `b` leaves scope, the value is dropped
    // with it (Lesson 05 rule 3 — the box just owns it differently).

    // Derefs chain through coercion: &Box<String> -> &String -> &str, so
    // Lesson 13's helper just works:
    let owned = Box::new(String::from("hello world"));
    println!("first_word(&Box<String>) = \"{}\"", first_word(&owned));

    // ...and the same for &mut — method calls coerce too:
    let mut boxed_vec: Box<Vec<i32>> = Box::new(vec![1, 2]);
    boxed_vec.push(3); // Box<Vec<i32>> coerces to &mut Vec<i32>
    println!("boxed vec: {:?}", *boxed_vec);

    println!();
}

/// RECURSIVE TYPES — Box's killer app. "A list is a head and another
/// list" — but "another list" can't be inline (infinite size), so it
/// lives behind a Box: one pointer wide, any length deep.
///
/// (The List enum and its functions live at the bottom of this file.)
fn recursive_types() {
    println!("== Recursive types: Box breaks the infinite size ==");

    // Without Box, this doesn't compile — uncomment and read (exercise 1):
    //
    // enum Unboxed {
    //     Cons(i32, Unboxed), // error: recursive type has infinite size
    //     Nil,
    // }
    // -> error[E0072]: recursive type `Unboxed` has infinite size
    //    (the compiler's help even says: insert a Box)

    // 1 -> 2 -> 3 -> Nil, built from nested Boxes:
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    print!("list: ");
    print_list(&list); // recursive print — see the helper at the bottom

    // Recursive data, recursive functions — the same shape twice:
    println!("sum:    {}", sum(&list));
    println!("length: {}", length(&list));

    // Exercise 2: extend the list and write `contains`.

    println!();
}

/// ANATOMY OF A SMART POINTER — what "smart" means: a struct that
/// implements `Deref` (so `*` and method calls work through it) and
/// usually `Drop` (custom cleanup). Here's the whole pattern in ~20
/// lines: `MyBox`, a hand-rolled Box.
///
/// (MyBox lives at the bottom of this file.)
fn anatomy_of_a_smart_pointer() {
    println!("== Anatomy of a smart pointer: Deref + Drop ==");

    let m = MyBox::new(String::from("hello"));

    println!("*m (explicit deref):            {}", *m);
    println!("m.len() (auto-deref call):      {}", m.len());
    //      ^ MyBox<String> -> String: Deref tells the compiler how

    // Drop fires when `m` leaves scope — watch for the '[MyBox]' line
    // printed just before the next section's header:
    println!("(watch for the [MyBox] line below — Drop fires at scope end)");

    println!();
} // <- m drops HERE: the Drop hook prints, THEN the inner String is freed

/// Rc<T> — REFERENCE COUNTING: many owners, one value.
///
/// Lesson 05's rule was ONE owner per value. Rc relaxes it (in a single
/// thread): any number of Rc clones share the value, and it's dropped
/// when the LAST clone goes away. Rc::clone copies the pointer and bumps
/// a counter — the value itself is never copied.
fn rc_shared_ownership() {
    println!("== Rc<T>: shared ownership ==");

    let a = Rc::new(String::from("shared"));
    println!(
        "after creation:         strong_count = {}",
        Rc::strong_count(&a)
    ); // 1

    let b = Rc::clone(&a); // clone = pointer copy + count bump, NOT value copy
    let c = Rc::clone(&a);
    println!(
        "after two Rc::clones:   strong_count = {}",
        Rc::strong_count(&a)
    ); // 3

    drop(b);
    drop(c);
    println!(
        "after dropping b, c:    strong_count = {}",
        Rc::strong_count(&a)
    ); // 1

    // An Rc is itself a VALUE — it follows Lesson 05's move rules.
    // Uncomment and read (exercise 3):
    //
    // let owned = Rc::new(5);
    // let moved = owned;        // the Rc moves, like any value
    // println!("{:?}", owned);  // error[E0382]: value borrowed here after move
    // println!("{:?}", moved);  // fine — `moved` owns the Rc now

    // Rc gives IMMUTABLE access only — mutation through it is a compile
    // error. Uncomment and read (exercise 4); RefCell (next section) is
    // the answer:
    //
    // let r = Rc::new(5);
    // *r += 1; // error[E0594]: cannot assign to data in an `Rc`
    //          // (no `DerefMut` for Rc — that's what RefCell adds)

    println!();
}

/// RefCell<T> — INTERIOR MUTABILITY: mutate through a shared (&)
/// reference. The borrow rules are Lesson 05's golden rule 1 — one &mut
/// XOR any number of & — but checked AT RUNTIME instead of compile time.
///
/// Why accept runtime checks? Because sometimes the compiler can't see
/// that your borrows don't overlap (data behind an Rc, data handed to
/// many callbacks). RefCell trades compile-time checking for flexibility
/// — and PANICS instead of misbehaving.
fn refcell_interior_mutability() {
    println!("== RefCell<T>: interior mutability ==");

    let cell = RefCell::new(5);

    // Read — borrow() hands back a guard (a &-like view):
    println!("value:        {}", *cell.borrow());

    // Mutate — borrow_mut() hands back a writable guard:
    *cell.borrow_mut() += 1;
    println!("after +1:     {}", *cell.borrow());

    // Guards are values — they release the borrow when dropped:
    {
        let mut guard = cell.borrow_mut();
        *guard += 10;
    } // <- guard dropped here; the mutable borrow is released
    println!("after block:  {}", *cell.borrow()); // fine again

    // The runtime rule — golden rule 1, enforced. Uncomment and watch
    // the PANIC (exercise 5):
    //
    // The runtime rule — golden rule 1, enforced. Uncomment and watch
    // the PANIC (exercise 5):
    //
    // let a = cell.borrow_mut();
    // let b = cell.borrow_mut(); // PANIC: two &mut borrows at once
    // println!("{a} {b}");
    // -> thread 'main' panicked ... "RefCell already borrowed"

    println!();
}

/// Rc<RefCell<T>> — THE classic combo: shared ownership (Rc) + mutation
/// (RefCell). This is THE Rust idiom for shared, mutable state in a
/// single thread — Lesson 11's TaskStore, reimagined as shared state.
fn rc_refcell_together() {
    println!("== Rc<RefCell<T>>: shared mutable state ==");

    let tasks = Rc::new(RefCell::new(Vec::new()));

    // Two "parts of the program" — each owns an Rc clone:
    let writer = Rc::clone(&tasks);
    let reader = Rc::clone(&tasks);

    add_task(&writer, "write lesson 14");
    add_task(&writer, "test lesson 14");
    add_task(&reader, "sleep on it");

    // Hold the read guard explicitly — guards are values you keep:
    let snapshot = reader.borrow();
    for task in snapshot.iter() {
        println!("  - {task}");
    }
    println!(
        "{} tasks, strong_count = {}",
        snapshot.len(),
        Rc::strong_count(&tasks)
    );

    // Exercise 6: add a third owner ("monitor") and read through it.

    println!();
}

/// CAPSTONE — a shared visit counter: Rc (shared ownership) + RefCell
/// (interior mutability) + `move` closures (Lesson 12). Three lessons in
/// one pattern — and it's THE idiom for shared state in single-threaded
/// Rust (GUIs, callbacks, app state).
fn capstone_shared_counter() {
    println!("== Capstone: shared state via move closures ==");

    let counter = Rc::new(RefCell::new(0));

    // Two closures, each OWNING its own Rc clone. `move` isn't decoration
    // here: without it the closure would borrow the block-local clone,
    // which dies with the block.
    {
        let visit = {
            let counter = Rc::clone(&counter);
            move || *counter.borrow_mut() += 1
        };
        let report = {
            let counter = Rc::clone(&counter);
            move || println!("  visits so far: {}", *counter.borrow())
        };

        visit();
        visit();
        visit();
        report();
        println!(
            "inside the block:  strong_count = {} (counter + 2 closures)",
            Rc::strong_count(&counter)
        );
    } // <- visit + report dropped here — their Rc clones released

    println!(
        "outside the block: strong_count = {} (back to 1)",
        Rc::strong_count(&counter)
    );

    // Note what made this work: the closures capture OWNED Rc clones
    // (move), mutate through RefCell (interior mutability), and every
    // borrow is still checked — at runtime. No unsafe, no data races.
    // (The multi-threaded version is Arc<Mutex<T>> — same shape.)

    println!();
}

// ============================================================================
// Helpers
// ============================================================================

/// A singly-linked list of i32s — the canonical recursive type. Each
/// `Cons` owns its tail through a Box: the enum is one pointer wide
/// (plus the i32), no matter how long the list gets.
enum List {
    Cons(i32, Box<List>),
    Nil,
}

/// Recursive print: match, print the head, recurse into the tail.
/// (`&Box<List>` coerces to `&List` at the call — deref coercion.)
fn print_list(list: &List) {
    match list {
        Cons(value, next) => {
            print!("{value} -> ");
            print_list(next);
        }
        Nil => println!("Nil"),
    }
}

/// Recursive sum — the same shape: head + sum(tail).
fn sum(list: &List) -> i32 {
    match list {
        Cons(head, tail) => *head + sum(tail),
        Nil => 0,
    }
}

/// Recursive length.
fn length(list: &List) -> usize {
    match list {
        Cons(_, tail) => 1 + length(tail),
        Nil => 0,
    }
}

/// A hand-rolled Box — the minimal smart-pointer pattern.
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(value: T) -> MyBox<T> {
        MyBox(value)
    }
}

/// `Deref` is what makes `*m` (and auto-deref method calls) work.
impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

/// `Drop` runs custom cleanup when the pointer is dropped. Box's real
/// Drop is what frees the heap allocation.
impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        println!("  [MyBox] dropping — cleanup runs before the inner value is freed");
    }
}

/// Lesson 13's `first_word`, again — this time called through a Box.
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or(s)
}

/// A function taking shared state by reference to the Rc — the shape
/// you'll see in real code (GUI callbacks, shared app state).
fn add_task(tasks: &Rc<RefCell<Vec<String>>>, title: &str) {
    tasks.borrow_mut().push(String::from(title));
    //      ^^^^^^^^^^ auto-derefs Rc -> RefCell, then borrows mutably
}
