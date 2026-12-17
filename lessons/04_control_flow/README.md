# Lesson 04 — Control Flow

## Concepts covered

| Concept | Key idea |
|---|---|
| `if` / `else if` / `else` | Condition must be a real `bool` — no truthy/falsy values (`if 1` doesn't compile). Chains evaluate top to bottom. |
| `if` as expression | `let x = if c { a } else { b };` — both branches must have the same type. |
| `match` | Exhaustive pattern matching: literals, or-patterns (`1 \| 5`), ranges (`0..=10`), destructuring, guards (`(x, y) if x == y`), `_` catch-all. First matching arm wins — order matters. Also an expression. |
| `loop` | Runs until `break`. `break value` makes the whole loop evaluate to that value. `continue` skips an iteration. |
| `while` | Condition checked **before** each iteration — body may run zero times. |
| `for` | The everyday loop: ranges (`0..5` exclusive, `0..=5` inclusive), arrays, `.iter()`. Chains: `.rev()`, `.step_by()`, `.enumerate()`. |
| Labels | `'name: loop` lets `break 'name` / `continue 'name` target a specific loop — essential for escaping nested loops. |
| String comparison | `==` compares **content**; `String` and `&str` compare with each other freely. Case-sensitive unless you `.to_lowercase()` both sides. Content queries: `.contains()`, `.starts_with()`, `.ends_with()`. |
| String searching | `for` + `if` + `break` finds the first exact match (store the index in an `Option`); normalize for case-insensitive prefixes; count matches with a counter. |
| Enums + `match` | An `enum` is ONE OF several variants, each optionally carrying data. `match` destructures each variant into fresh bindings, enforces exhaustiveness, and supports literal patterns (`KeyPress('q')`) — specific arms before general ones. |
| `Option` is an enum | `Some(T)` / `None` — pattern matching on them is everywhere in Rust. |

## Run it

From the repository root:

```bash
cargo run -p control_flow
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **No truthy values.** Uncomment the `if 1 { ... }` line in `if_else()`
   and read the error. Fix it the Rust way (`if n != 0`), then try the
   string version too.
2. **Match exhaustiveness.** In `match_basics()`, delete the
   `_ => "weird day"` arm, run, and read the "non-exhaustive patterns"
   error. Put it back when done.
3. **The infinite loop.** Uncomment the danger block in `while_loops()`,
   run it, watch it hang, and stop it with **Ctrl+C**. Then fix it by
   adding `stuck += 1;`.
4. **FizzBuzz.** Write a `for i in 1..=20` loop that prints `Fizz`, `Buzz`,
   `FizzBuzz`, or the number — divisible by 3, by 5, or by both. Classic
   interview question, Rust edition: try `if`/`else if` first, then redo it
   with `match` and guards.
5. **Labels in action.** In `labels_and_breaks()`, change the target to
   `i * j == 5`, then remove the `'outer:` label and the `'outer` from the
   `break` — observe how the inner-only `break` changes the behavior.
6. **Sum challenge.** Using a single `for` loop, compute the sum of all
   even numbers from 1 to 100 (answer: 2550). Do it twice: once with an
   `if` inside the loop, once with `(2..=100).step_by(2)`.
7. **Enum exhaustiveness.** In `enum_matching()`, delete the
   `Event::Quit => ...` arm and read the compiler's "non-exhaustive
   patterns" error — it names exactly what you missed. Then add a new
   variant `Event::Resize { width: u32, height: u32 }` to the enum: the
   compiler will point you at the `match` that now needs a new arm.
   Add one (e.g. `"resized to WxH"`) and run.
8. **Case-insensitive search.** In `finding_matching_strings()`, change
   `target` to `"BOB"` and make the exact match case-insensitive (hint:
   compare `name.to_lowercase()` with `target.to_lowercase()`). Check
   whether it finds the first `bob` or the second `Bob` — and why.

## What's next

Lesson 05: ownership and borrowing — the heart of Rust.