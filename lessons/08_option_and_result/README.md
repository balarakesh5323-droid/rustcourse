# Lesson 08 — Option, Result, and Error Handling

## Concepts covered

| Concept | Key idea |
|---|---|
| Closures (quickstart) | `\|x\| x * 2` — anonymous functions you can bind and pass around. Option/Result methods need them. Full lesson later. |
| Option as an API | Return `Option<T>` when "no value" is a **normal** outcome (search, lookup, optional fields). The caller decides what `None` means. |
| `.map` | Transform the value inside an `Option`, only if there is one. |
| `.filter` | Keep the value only if it passes a test (`None` otherwise). |
| `.unwrap_or_else` | **Lazy** fallback — the closure runs only for `None`/`Err`. |
| `.and_then` | Chain steps that each return `Option`/`Result` without nesting. |
| `.ok_or` / `.ok` | Flip `Option` → `Result` / `Result` → `Option`. The bridges between the two enums. |
| Custom error enums | Your app's errors, in your app's language: `enum ConfigError { Empty, BadFormat(..), ... }`. |
| `.map_err` | Convert a foreign error (e.g. `ParseIntError`) into YOUR error type, then `?`. |
| `?` chains | Multiple failure points in one function — each `?` can return early. |
| Lifetimes `'a` (preview) | "The reference I return lives as long as the input borrow." Copy the `find_name` pattern; full lesson later. |
| `panic!` / `assert!` | For **bugs**: an invariant was violated → stop loudly. Not for expected failures. |
| Error philosophy | `panic!` = bug ("can't happen"), `Result` = expected failure (bad input, missing file, network). Failures are data. |
| `main() -> Result` | Top-level handling: `?` chains propagate failures to `main`; Rust prints `Error: ...` and exits with code 1 — no `unwrap` anywhere. |

## Real-world notes

- Real code defines its **own error types** and converts std errors into them with `map_err` — std errors describe mechanics, your errors describe meaning.
- Prefer `?` + custom errors in app/library code; `unwrap`/`expect` are for prototypes and true "can't happen" bugs (always with a message).
- Combinators (`map` / `filter` / `and_then`) keep pipelines flat — deeply nested `match` is the smell they replace.
- `parse_config()` in this lesson is the shape of real parsing/validation code: early returns for cheap checks, `ok_or_else` + `?` for missing parts, `map_err` + `?` for conversions, plain `match` when it's clearest.
- Real CLIs usually write `fn main() -> Result<(), Box<dyn std::error::Error>>` (trait objects — later lesson); this lesson's `main` returns our own `ConfigError` so the pattern stays visible.

## Run it

From the repository root:

```bash
cargo run -p option_and_result
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Combinator chain.** Chain three combinators in one expression:
   `input.and_then(|s| s.parse::<i32>().ok()).filter(|n| *n > 100).map(|n| n * 2)`
   with `input = Some("150")` (expect `Some(300)`) and with
   `Some("50")` (expect `None`). Explain each step.
2. **Lazy vs eager.** Compare `Some(5).unwrap_or(slow_default())` with
   `Some(5).unwrap_or_else(slow_default)` — which one runs `slow_default`
   and why does that matter when the default is expensive?
3. **Extend `describe`.** The `ConfigError::describe` method in this
   lesson prints human-readable messages. Add a `TooShort(String)`
   variant for lines with fewer than two parts, handle it in
   `parse_config`, and add its arm to `describe` (the compiler will
   point you at the match).
4. **Keep the cause.** In `parse_config`, the `map_err(|_| ...)` throws
   away the original `ParseIntError`. Change the closure to include it:
   `|e| ConfigError::InvalidPort(format!("{} ({e})", port_str))` — now the
   error message says *why* the port was invalid.
5. **Your own Option API.** Write `fn find_longest(names: &Vec<String>) -> Option<usize>`
   returning the index of the longest name (`None` for an empty vec).
   Test it with an empty vec and print the winner's name.
6. **Startup hardening.** In `real_world_app()`: (a) collect the successful
   `Config`s into a `Vec<Config>` with a plain `for` loop and print them
   all at the end; (b) add a rule that rejects the host `"localhost"`
   (add an `InsecureHost(String)` variant to `ConfigError` and handle it
   in `parse_config`).
7. **Top-level failure.** In `error_handling()`:
   (a) change `load_port("9090")?` to `load_port("99999")?` and run —
   the `Err` propagates through `?` all the way to `main`, Rust prints
   `Error: InvalidPort("99999")`, and the process exits with code 1
   (check with `echo $LASTEXITCODE` in PowerShell). Notice the later
   sections never ran — the error stopped everything.
   (b) uncomment the `panic!` line and watch the program stop: panics
   are for bugs, not data.

## What's next

Lesson 09: collections and their useful methods — `Vec`, `String`, `HashMap`, and the iterator toolkit.