# Lesson 06 — Structs

## Concepts covered

| Concept | Key idea |
|---|---|
| Struct definition | `struct User { ... }` names a type with typed fields. The definition creates a TYPE; a literal creates a value. |
| Struct literal | `User { username: ..., ... }` — every field is required. |
| Field init shorthand | `email` means `email: email` when a variable shares the field's name. |
| `..` update syntax | `User { email, ..user }` fills the rest from `user` — non-Copy fields (String!) are **moved**, so `user` can't be used as a whole afterwards. |
| Tuple structs | `struct Meters(f64);` — lightweight newtypes, access with `.0`. Free type safety: `Meters` ≠ `f64` for the compiler. |
| Unit structs | `struct Ping;` — zero fields; used as markers/type tags. |
| Methods | Live in `impl` blocks, first parameter is `self`, called with `.method()`. |
| `&self` | Borrow to **read** — most common; caller keeps ownership. |
| `&mut self` | Borrow to **change** in place — only one at a time (golden rule 1, Lesson 05). |
| `self` | **Consume** — take ownership (e.g. `close()`, `into_record()`); the value is gone afterwards. |
| Associated functions | No `self`; called with `::`. Convention: `new()` constructor returning `Self`. |
| `#[derive(...)]` | Auto-implement traits: `Debug` (`{:?}`), `Clone` (`.clone()`), `PartialEq` (`==` compares contents field by field). |
| Structs in collections | `&` / `&mut` iteration works exactly like Lesson 05; searching returns a borrow (`&User`), the Vec keeps owning. |

## Real-world notes

- **Money in integer cents** — floats lie about decimals (Lesson 02). Real banking code stores cents.
- **Validate, don't panic** — `withdraw` returns `false` on insufficient funds; the caller decides.
- **Consuming methods model state transitions** — `close(self)` makes "use after close" a compile error, not a runtime bug.
- **`new()` everywhere** — the constructor convention appears in nearly every Rust crate you'll read.

## Run it

From the repository root:

```bash
cargo run -p structs
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Partial move.** In `defining_and_creating()`, uncomment
   `println!("{}", user.username);` after the `..user` line and read the
   "value moved" error. Which fields were moved, and which were copied?
   (Hint: `String` vs `bool`/`u32`.)
2. **Compiler-guided field addition.** Add an `age: u32` field to `User`.
   The compiler will now reject every place that builds a `User` without
   it — fix each one it points you to (the literal, `new()`, ...).
3. **Method flavors.** Change `describe()` from `&self` to `self`, run,
   and read why you can no longer call it on a `User` you still need.
   Change it back.
4. **Tuple struct type safety.** Uncomment `let bad = width + 3.0;` in
   `tuple_and_unit_structs()` and read the error. Fix it two ways:
   (a) using `width.0`, (b) by constructing a new `Meters`.
5. **Derive Default.** Add `Default` to `Point`'s derive list and print
   `Point::default()`. What values do `x` and `y` get, and why?
6. **Transfer money.** Add a method to `Account`:

   ```rust
   fn transfer(&mut self, other: &mut Account, cents: i64) -> bool
   ```

   that moves `cents` from `self` to `other` (returning `false` on
   insufficient funds). Demo it with two accounts. Then try
   `acct.transfer(&mut acct, 10)` on the SAME account and read the
   "cannot borrow as mutable more than once" error — golden rule 1 from
   Lesson 05 in action.

## What's next

Lesson 07: enums and pattern matching — `Option`, `Result`, and the `?` operator.