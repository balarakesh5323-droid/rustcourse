# Lesson 01 — Variables and Mutability

## Concepts covered

| Concept | Key idea |
|---|---|
| `let` | Binds a name to a value. **Immutable by default.** |
| `let mut` | Opts into mutability. Only use when you need to change the value. |
| Shadowing | `let x = ...` again creates a *new* variable — may change the type, no `mut` needed. |
| `const` | Always immutable, type annotation **required**, `SCREAMING_SNAKE_CASE` naming. |
| Types & inference | Compiler infers types; `i32` and `f64` are the defaults. Annotate with `let x: type = ...`. |

## Run it

From the repository root:

```bash
cargo run -p variables_and_mutability
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Break the rules.** In `immutable_variables()`, uncomment `x = 6;` and run.
   Read the error message — Rust tells you exactly what to do. Then fix it
   (add `mut` to the binding) and run again.
2. **Mut warnings and errors.** Add `mut` to a variable you never change,
   e.g. `let mut age = 30;` in `types_and_inference()`, and observe the
   `unused_mut` warning. Then remove `mut` from `counter` and observe the
   assignment error instead.
3. **Shadowing without `mut`.** Add these lines inside `shadowing()` and
   explain why no `mut` is needed:

   ```rust
   let n = 1;
   let n = n + 1;         // same type, new value
   let n = n.to_string(); // different type!
   println!("n = {n}");
   ```
4. **Fix the mismatch.** Uncomment `// let bad = age + 12_i64;` in
   `types_and_inference()` and read the error. Then fix it by annotating `age`
   as `i64` instead.

## What's next

Lesson 02: data types — scalars, tuples, arrays, and strings.