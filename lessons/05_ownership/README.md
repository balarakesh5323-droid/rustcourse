# Lesson 05 — Ownership, Borrowing & References

## Concepts covered

| Concept | Key idea |
|---|---|
| Ownership rule 1 | Every value has exactly **one owner** (a variable). |
| Ownership rule 2 | Ownership can be **moved** (assigned, passed, returned) — but only one owner exists at a time. |
| Ownership rule 3 | When the owner leaves scope, the value is **dropped** (freed). Automatic — no GC, no `free()`. |
| Move vs Copy | Heap-owning types (`String`, `Vec`, `HashMap`) **move**; small stack-only types (`i32`, `bool`, `char`, `f64`, tuples of Copy) are **copied** — the original stays valid. |
| Functions & ownership | Passing a value can move it into the callee (caller loses access); returning moves it back. `.clone()` is the explicit, intentional deep copy. |
| References `&T` | Immutable borrow: "look, don't touch". Any number may coexist. Caller keeps ownership. |
| Mutable references `&mut T` | Read-write borrow: exactly **one** at a time, and **no** `&` alive simultaneously. |
| Golden rule 1 | Either one `&mut` **XOR** any number of `&` — never both. |
| Golden rule 2 | References never **dangle** — they can't outlive the value they point to. |
| `if let` | "Match, but only for the `Some` case" — used constantly with `Option`. |

## Real-world cheat sheet — which tool, when?

| Situation in a real app | Reach for |
|---|---|
| Function only **reads** data (count, log, validate) | Borrow: `&T`, `&str`, `&[T]` |
| Function must **change** data in place | Mutable borrow: `&mut T` |
| Function **takes data away** (stores, archives, consumes) | Ownership: `T` (move) |
| You genuinely need an independent copy | `.clone()` |
| Small stack-only values (`i32`, `bool`, `char`…) | Automatic copy — don't think about it |
| Shared state (store, cache, session map) that callers peek/update | `get()` / `get_mut()` / `remove()` — see `real_world_session_store()` |

## Run it

From the repository root:

```bash
cargo run -p ownership
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Use after move.** Uncomment `println!("{s}");` in `ownership_rules()`
   and read the "use of moved value" error. Then fix it two ways: (a) with
   `.clone()`, (b) by borrowing (`&s`) instead. Undo both fixes when done.
2. **Break golden rule 1.** Uncomment the `r1`/`r2` lines in
   `references_and_borrowing()` and read the "also borrowed as immutable"
   error. Then try two `&mut` borrows instead (`let a = &mut greeting;
   let b = &mut greeting;`) and read that error too.
3. **Dangling reference.** Write this function and read the error about
   returning a reference to data owned by the current function:

   ```rust
   fn dangling() -> &String {
       let s = String::from("bye");
       &s // s is dropped when the function ends — this would dangle
   }
   ```
4. **Borrow vs move signatures.** Change `consume(s: String)` to
   `consume(s: &String)`, run, and notice the caller can now use `s`
   afterwards. When would you prefer each signature in a real API?
5. **Extend the user store.** In `real_world_session_store()`: add a
   `carol` user, "log her in" twice with two `get_mut` calls (her
   `login_count` should reach 2), then `remove` her and print that you
   own her data again.
6. **Extend the log pipeline.** In `real_world_logs()`: add a `DEBUG`
   line to the batch, count it with `count_containing`, and change the
   archive condition so `WARN` lines are archived too.

## What's next

Lesson 06: structs — modeling data properly (`User` got a taste here).