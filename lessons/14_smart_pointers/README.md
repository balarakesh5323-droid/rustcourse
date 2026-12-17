# Lesson 14 — Smart Pointers: Box, Rc, and RefCell

Values own their data (Lesson 05), references borrow it (05/13), closures
capture it (12). Smart pointers are a third way to hold data: structs that
*own* what they point to and implement `Deref`, so `*` and method calls
just work. No lifetimes anywhere — these are about owning differently.

## Concepts covered

| Concept | Key idea |
|---|---|
| Smart pointer | A struct implementing `Deref` (usually `Drop` too) that owns its contents. `MyBox` in this lesson is the whole pattern in 20 lines. |
| `Box<T>` | Owns a value on the heap. Uses: recursive types (fixed size), big or unsized data. `Box::new`, `*b`. |
| Recursive types | `enum List { Cons(i32, Box<List>), Nil }` — Box breaks the infinite size (`E0072` without it). Recursive data → recursive functions. |
| `Deref` | Powers `*ptr` and auto-deref method calls; coercion chains like `&Box<String>` → `&str` (Lesson 13's `first_word` works through a Box). |
| `Drop` | Cleanup hook when the value is dropped — runs *before* the inner value is freed. |
| `Rc<T>` | Reference counting: many owners, one value, single-threaded. `Rc::clone` = pointer copy + count bump (never a value copy); the value drops when the **last** clone goes. `Rc::strong_count` watches it. |
| Rc move rules | An `Rc` is itself a value — it moves per Lesson 05; sharing requires the explicit `Rc::clone`. |
| `RefCell<T>` | Interior mutability: mutate through `&`. Golden rule 1 (one `&mut` XOR any `&`) checked at **runtime** — panics (`BorrowMutError`) instead of misbehaving. |
| Borrow guards | `borrow()` / `borrow_mut()` return guards (`Ref` / `RefMut`) — values that release the borrow when dropped. |
| `Rc<RefCell<T>>` | THE idiom for shared mutable state in one thread — Lesson 11's TaskStore as shared state; `add_task(&Rc<RefCell<...>>)` is the real-code shape. |
| `move` closures + Rc | Lesson 12's capstone pattern: each `move` closure owns an `Rc` clone; count returns to 1 when they drop. |
| Beyond this lesson | `Weak<T>` breaks `Rc` cycles; `Arc<Mutex<T>>` is the multi-threaded cousin (same shape, thread-safe). |

## Real-world notes

- Reach for `Box` when you need a fixed size (recursion) or heap ownership; the compiler never forces it otherwise.
- `Rc` + `RefCell` are **single-threaded only** — they're deliberately not `Send`/`Sync`. The multi-threaded version is `Arc<Mutex<T>>` (Lesson 15).
- `RefCell` panics on borrow violations instead of failing to compile — acceptable when your logic guarantees no overlap (typical in UI code); the panic *is* the bug report.
- `Rc` cycles (two owners pointing at each other) leak forever — `Weak<T>` breaks them. You'll meet it building trees/graphs.
- `Rc::clone` is cheap (a counter bump) but not free; prefer `&T` parameters when a function only borrows — Lesson 05's cheat sheet still applies.
- Interior mutability costs runtime checks and guards. Use it when the compile-time rules genuinely can't express your sharing — not by default.

## Run it

From the repository root:

```bash
cargo run -p smart_pointers
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The infinite-size probe.** In `recursive_types()`, uncomment the
   `Unboxed` enum and read `error[E0072]` — the compiler even suggests
   inserting a Box. Comment it back.
2. **Extend the list.** Prepend a node to the existing list
   (`let longer = Cons(0, Box::new(list));` — it *moves* the list,
   Lesson 05), then write `fn contains(list: &List, target: i32) -> bool`
   recursively (`*head == target || contains(tail, target)`) and print
   the result for a value in the list and one not in it.
3. **Move rules, again.** In `rc_shared_ownership()`, uncomment the move
   probe and read `error[E0382]` ("value borrowed here after move") — an
   `Rc` is a value; `Rc::clone` is the explicit sharing tool (note the
   second print: `moved` is fine — it owns the Rc now). Comment it back.
4. **No mutation through Rc.** Uncomment the `*r += 1` probe and read
   `error[E0594]`: "cannot assign to data in an `Rc`" — there's no
   `DerefMut` for `Rc`. Note how the error points you straight at the
   RefCell pattern. Comment it back.
5. **The panic probe.** In `refcell_interior_mutability()`, uncomment the
   double `borrow_mut()` and watch the runtime panic — *"RefCell already
   borrowed"*. Comment it back. Then try two `borrow()` calls plus one
   `borrow_mut()` and watch it panic the same way (two `&`s are fine;
   the `&mut` while they're alive is what breaks the rule).
6. **A third owner.** In `rc_refcell_together()`, add a third
   `Rc::clone` called `monitor`, print `strong_count` before and after,
   and read the task list through the monitor's `borrow()`.
7. **Capstone extension.** Add a `reset` closure
   (`move || *counter.borrow_mut() = 0`), call it between `visit()`s, and
   report — `strong_count` inside the block should now be 4. Then try
   passing `visit` to a `fn apply_twice(f: impl Fn())` helper (Lesson 12)
   and note it still works: `visit` is an `Fn` closure, because
   `RefCell::borrow_mut` only needs `&self`.

## What's next

Lesson 15: async and concurrency — threads, channels, and `Arc<Mutex<T>>`:
the same ownership rules you just met, now enforced across threads.
