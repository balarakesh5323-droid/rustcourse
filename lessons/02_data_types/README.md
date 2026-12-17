# Lesson 02 — Data Types

## Concepts covered

Rust is **statically typed**: every value has a type known at compile time.
Types split into **scalar** (one value) and **compound** (multiple values) groups.

| Concept | Key idea |
|---|---|
| Integers | `i8`..`i128` (signed), `u8`..`u128` (unsigned), `isize`/`usize` (pointer-sized). Default: **`i32`**. Suffix (`42_u8`) or annotation (`let x: u8`) to pick another. |
| Floats | `f32`, `f64`. Default: **`f64`**. Not exact — avoid `==` comparisons; use cents for money. |
| Integer division | `7 / 2` is `3` — the fraction is discarded. Use floats (`7.0 / 2.0`) for decimals. |
| `bool` | `true` / `false` only. Expressions like `1 > 2` produce bools. |
| `char` | One Unicode scalar value in **single** quotes, always **4 bytes** (`'R'`, `'🦀'`, `'\u{a5}'`). |
| `String` vs `&str` | `String` = owned, growable, heap. `&str` = borrowed view/slice. Literals are `&str`. |
| Tuples | Fixed size, **mixed** types: `(i32, f64)`. Access via `.0` or destructure. `()` = unit type. |
| Arrays | Fixed size, **same** type, type is `[T; N]`. `[0; 8]` repeats. Indexing out of bounds **panics** — use `.get()`. |
| Type aliases | `type Kilometres = i32;` — a name, not a new type. |

## Run it

From the repository root:

```bash
cargo run -p data_types
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Overflow panic.** Uncomment `let overflow = 255_u8 + 1;` in `integers()`
   and run. In a debug build this *panics* — Rust treats integer overflow as
   a bug, not a silent wraparound. Read the message, then try
   `cargo run -p data_types --release` to see the wrapping behaviour instead.
   Comment the line back out when done.
2. **Division trap.** In `floating_point()`, change `precise` to `7 / 2`
   (integers) and observe the truncated result. Then think about what
   `7.0 / 2.0 * 2.0 == 7.0` evaluates to and why floats can surprise you.
3. **Array out of bounds.** Uncomment `let boom = nums[10];` in `arrays()`,
   run, and read the panic message ("index out of bounds"). Then replace it
   with `let maybe = nums.get(10);` and observe the safe `None` instead.
4. **char vs &str.** In `booleans_and_chars()`, uncomment the `bad` line.
   Read why `"a"` (double quotes, a `&str`) can't be a `char`, and fix it.
5. **Build a type.** Declare one variable of each scalar type you've met
   (`i8`, `u64`, `f32`, `bool`, `char`) with explicit annotations, plus one
   tuple and one array, and print them all with a single `println!`.

## What's next

Lesson 03: functions — parameters, statements vs. expressions, implicit returns, and recursion.