# Lesson 10 — Traits and Generics

## Concepts covered

| Concept | Key idea |
|---|---|
| Trait | Shared behavior — a contract of methods a type can implement. `trait Summary { fn summarize(&self) -> String; }` |
| Required vs default methods | Required: every implementor must provide. Default: comes free, override selectively — traits can evolve without breaking implementors. |
| `impl Trait for Type` | The promise: "this type has these methods." |
| Trait bounds | `fn f<T: Summary>(x: &T)` — "any `T` that implements `Summary`." One function, many types. |
| Generic function | `fn largest<T: PartialOrd>(list: &[T]) -> &T` — the type is decided at the call site, inferred or annotated. |
| Generic struct | `struct Pair<T>` — the type is decided when you build the value. |
| Bounds on `impl` | `impl<T: Display> Pair<T>` — methods exist ONLY when the bound holds. |
| `where` clause | `fn f<T>(x: &T) where T: Clone + Display` — same bounds, more readable for complex cases. |
| Monomorphization | The compiler emits one copy of the code per type used — generics have **zero runtime cost**. |
| `Display` vs `Debug` | `{}` is for users — write it by hand (`fmt::Display` + `write!`); `{:?}` is for developers — derive it. |
| Trait objects | `Box<dyn Shape>` — heterogeneous collections with runtime dispatch. Generics = compile-time; `dyn` = runtime. |
| You already use traits | `#[derive]` (Lesson 06), closures implement `Fn` (Lesson 08), `+` is `Add`, `for` runs on `IntoIterator` (Lesson 09). |

## Real-world notes

- Nearly every Rust API is trait-based — `Iterator`, `Display`, `Clone`, `From`/`Into`... learning traits *is* learning the standard library.
- Prefer generics (zero-cost, more optimization headroom); reach for `Box<dyn Trait>` when you need *different* types in one collection.
- Default methods are how libraries add capability to a trait without breaking existing code.
- Write `Display` for anything users will print; keep `Debug` derived for logs and `{:?}`.

## Run it

From the repository root:

```bash
cargo run -p traits_and_generics
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **A third implementor.** Add a `Photo { caption: String }` struct,
   implement `Summary` for it, and pass it to `print_summary` (the
   commented line is waiting). The compiler is the contract checker:
   forget a required method and it tells you exactly what's missing.
2. **Override the default.** Implement `preview` for `Tweet` so it
   truncates the summarized content to 20 characters and adds `…`
   (hint: `chars().take(20)` from Lesson 09 — `String` slicing by byte
   index would panic on a char boundary).
3. **Generic toolkit.** Write

   ```rust
   fn count_matches<T: PartialEq>(list: &[T], target: &T) -> usize
   ```

   using the iterator toolkit from Lesson 09 (`filter` + `count`).
   Test it with numbers and with strings.
4. **Bounds are real.** Uncomment the closure lines in
   `generic_types()` and read the error: closures are perfectly good
   values, but they don't implement `Display`, so `describe()` doesn't
   exist for `Pair<{closure}>`. Fix the print by deriving `Debug` on
   `Pair` and using `{:?}` instead — and notice which formatting face
   you had to fall back to.
5. **Fahrenheit.** Add `fn to_fahrenheit(&self) -> f64` to `Celsius`
   (F = C·9/5 + 32), create a `Fahrenheit(f64)` tuple struct with its
   own `Display` impl, and print a conversion table for 0, 37.5, and
   100 degrees.
6. **New shape, new types, same collection.** Add `Triangle { base: f64,
   height: f64 }`, implement `Shape`, and override `describe()` for it
   to include the base and height. Push it into the
   `Vec<Box<dyn Shape>>` — the trait object list doesn't care how many
   types it holds. That's the point.

## What's next

Lesson 11: modules, crates, and project organization — file layout, architecture, and build patterns. Lifetimes (promised in Lesson 08) get their own lesson right after.