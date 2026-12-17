# Lesson 03 — Functions

## Concepts covered

| Concept | Key idea |
|---|---|
| Declaring | `fn name(param: Type, ...) -> Ret { }` — every parameter is typed; the return type goes after `->` (default: unit `()`). Definition order doesn't matter. |
| Statements vs expressions | Statements do things and end with `;`; expressions evaluate to a value. `if`/`else` and `{ }` blocks are expressions. |
| The `;` gotcha | A trailing `;` turns an expression into a statement — the block then evaluates to `()`. |
| Returning | The last expression (no `;`) returns implicitly; use `return` for early exits only. |
| Never type `!` | Functions that never return (panic, endless loop) have type `!`, which coerces to any type. |
| Recursion | A function calling itself — always include a base case, or you get a stack overflow. |
| Functions as values | A function name is a value of type `fn(...) -> ...`: store it, pass it, put it in arrays. |

## Run it

From the repository root:

```bash
cargo run -p functions
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The semicolon kills the value.** In `statements_vs_expressions()`, add a
   `;` after `x + 1` in the block, then uncomment `let z = y + 1;` and read
   the error — `y` is now `()`, not an integer. Undo both changes when done.
2. **`if` needs `else` to be a value.** Uncomment `let mood = if true { 1 };`
   and read why an `if` without `else` has type `()`.
3. **Early return.** Rewrite `largest()` (in `basic_functions`) to use an
   early `return` instead of `if`/`else` as an expression, and check the
   output didn't change.
4. **Meet the never type.** Uncomment `fail();` in `returning_values()`,
   run, and read the panic message. Note the function's type is `!` —
   "never returns". Comment it back out when done.
5. **Functions as values.** Write your own `fn triple(x: i32) -> i32` and
   add it to the `ops` array in `functions_as_values()`.
6. **Docs.** Add a `///` doc comment above `square()`, then run
   `cargo doc -p functions --open` to see the generated documentation.

## What's next

Lesson 04: control flow — `if`, `match`, and loops.