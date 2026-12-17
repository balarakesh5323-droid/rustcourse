# Lesson 17 — Serde and serde_json: Every Use Case

Lesson 16's server spoke JSON in every handler. This lesson opens the
envelope: **serde** is Rust's serialization framework (one data model,
many formats), **serde_json** is the JSON format — and together they are
the plumbing under every config file, API payload, and log line in Rust.
Everything is deterministic: no network, no files, no runtime.

## Concepts covered

| Concept | Key idea |
|---|---|
| Framework vs format | serde defines ONE data model + the derive machinery; serde_json/toml/yaml/bincode are interchangeable encodings. The `#[serde(...)]` attributes work with all of them. |
| Round trip | `#[derive(Serialize, Deserialize)]` + `to_string` out / `from_str` back. `from_str` is generic over the target — the annotation or turbofish tells serde what to build. |
| Pretty vs compact | `to_string_pretty` is the same data indented for humans (and for writing config files back). |
| `rename_all` / `rename` | Field-name translation: `"camelCase"` for JS interop, one-off `rename` for that one weird API key. |
| `skip` family | `skip` (neither direction), `skip_serializing` (secrets stay home), `skip_deserializing` (server-assigned values), `skip_serializing_if` (hide empty `Option`s). |
| `default` | Missing field → `Default`, or your own fallback via `default = "fn"` — old configs keep working as the program grows. |
| `flatten` / `transparent` | Splice another struct's fields in at this level; newtypes serialize as the inner value with no wrapper. |
| Enums in JSON | JSON has no enum, so serde invents the shape: externally tagged (default), internally tagged (`tag = "type"`), adjacently tagged (`tag` + `content`), untagged (try variants in order). |
| `Value` + `json!` | Dynamic traversal for shapes you don't control: `v["key"]` never panics (missing → `Null`), `.get()` distinguishes missing from null, `.as_*()` checks types, `json!` builds inline. |
| Error anatomy | Syntax errors carry line/column; type errors say expected-vs-got (`2.5` is not a `u32`); `deny_unknown_fields` turns config typos into errors. |
| Config pattern | Struct tree mirroring the file + defaults + pretty round trip — the capstone. Same structs swap JSON ↔ TOML ↔ an axum API. |

## Real-world notes

- camelCase (`rename_all = "camelCase"`) is the JS-world default; Rust
  keeps snake_case and translates at the boundary. That boundary is
  exactly what serde attributes are for.
- Lenient vs strict: by default unknown fields are IGNORED (forward
  compatible — new server fields don't break old clients).
  `deny_unknown_fields` is the opposite bet: catch config typos at the
  door. It cannot be combined with `flatten`.
- Untagged enums deserialize by TRYING variants in order and buffer the
  value; a failure is the vague `data did not match any variant of
  untagged enum ...`. Tagged enums give precise errors — prefer them
  when you control both sides.
- Numeric strictness is intentional: JSON has one number type, and
  `2.5` → `u32` is an error, not a truncation. Use `f64` when fractions
  are expected; `serde_json::Number` when you want to inspect one.
- Secrets: `#[serde(skip_serializing)]` on a password hash is the
  one-annotation fix for "why is this in the API response?". Lesson 16
  used separate `NewTask`/`Task` structs; `skip_deserializing` on one
  struct is the alternative.
- Files and streams: `from_slice` / `from_reader` / `to_writer` do the
  same work over bytes; this lesson sticks to strings so the output is
  deterministic.
- Beyond this lesson: hand-written `impl Serialize/Deserialize` for
  types you don't own, `#[serde(with = "...")]` for per-field custom
  encoding, borrowed deserialization (`&str` instead of `String`) for
  zero-copy parsing. All same machinery, more annotations.

## Run it

From the repository root:

```bash
cargo run -p serde_and_serde_json
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **The missing derive.** In `round_trip()`, uncomment the `Inner` /
   `Outer` probe — a nested struct without `#[derive(Deserialize)]`.
   Read `error[E0277]`: the trait bound `Inner: serde::Deserialize<'de>`
   is not satisfied. Serde needs the derive on EVERY type in the tree,
   not just the top one. Comment it back.
2. **The unwrap habit (syntax).** In `errors_and_strictness()`,
   uncomment the first probe line — `from_str("{oops}").unwrap()`. The
   syntax error you just read as a printout becomes a panic that kills
   `main`: ``called `Result::unwrap()` on an `Err` value: Error("key
   must be a string", line: 1, column: 2)``. This is what untrusted
   input + `unwrap()` looks like in production. Comment it back.
3. **The unwrap habit (type).** Uncomment the second probe:
   `{"level": 2.5}` into a `u32` field. Same shape of panic —
   `Error("invalid type: floating point `2.5`, expected u32", ...)`:
   the message names the value AND the expected type. Comment it back.
4. **The unwrap habit (unknown field).** Uncomment the third probe:
   `deny_unknown_fields` + a misspelled key —
   `Error("unknown field `typo`, expected `name`", ...)`. The typo that
   lenient parsing would swallow is now a hard error. Comment it back.
5. **Lenient vs strict.** Add `#[serde(deny_unknown_fields)]` to
   `ApiUser` in `shapes()`. Rerun: the "deserialize" demo now FAILS —
   its input contains `unexpectedField`. Read the error, understand
   which bet the annotation makes (typos vs forward compatibility),
   then remove it.
6. **Enum in the config.** In the capstone, replace `log_level: String`
   with a real enum: `#[serde(rename_all = "snake_case")] enum LogLevel
   { Trace, Debug, Info, Warn, Error }`, with
   `#[serde(default = "...")]` returning `LogLevel::Info`. The config
   file string stays valid, the round trip still passes — and a bad
   level in the file is now a parse error instead of a runtime
   surprise. That's enums (Lesson 07) + serde working as one system.

## What's next

Lesson 18 goes back to the server and takes its routing layer apart:
`Path`/`Query` extraction in depth, `MethodRouter` combinators,
nest/merge, middleware with `from_fn`, and the `Router<S>`/`FromRef`
state machinery — the axum deep-dive Lesson 16 only skimmed. Beyond
that, the menu (rough order of payoff): the `toml`/`yaml` crates (same
derives, new format — config files in the wild), the error-handling
ecosystem (`thiserror`, `anyhow`) for library-grade `Result`s, and then
building the thing you actually want: a CLI that reads a config, or an
API server (Lesson 16) backed by a real database. The language is yours
— go build with it.
