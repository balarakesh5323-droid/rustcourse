---
id: advanced-pattern-matching-and-let-else
title: Advanced Pattern Matching, let...else, matches! & Slice Patterns
shortDescription: "`let...else` early returns, `matches!` macro, refutable vs irrefutable patterns, slice patterns (`[head, tail @ ..]`), and `#[non_exhaustive]`."
category: types-and-data-structures
difficulty: intermediate
tags:
  - pattern-matching
  - let-else
  - matches
  - slice-patterns
  - non_exhaustive
aliases:
  - let...else
  - slice patterns
  - refutable patterns
prerequisites:
  - control-flow-and-matching
  - enums-and-pattern-matching
related:
  - option-and-result-error-handling
projects:
  - 28_advanced_pattern_matching
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Patterns and Matching
    url: https://doc.rust-lang.org/book/ch19-00-patterns.html
  - title: Rust Reference - let-else Statements
    url: https://doc.rust-lang.org/reference/statements.html#let-statements
---

## 1. What Is It?

**Quick Explanation:** Beyond basic `match`, modern Rust provides `let PAT = expr else { diverge };` for flat happy-path control flow, `matches!(expr, PAT)` for boolean pattern predicates, and slice patterns (`[verb, args @ ..]`) for matching variable-length slices without manual indexing.

**Deep Dive:** Patterns are either **irrefutable** (always match, e.g. `let (x, y) = pair;`) or **refutable** (can fail, e.g. `Some(v)` or `[head, tail @ ..]`). `let...else` bridges refutable patterns into flat code: if the pattern fails, the `else` block must diverge (`return`, `break`, `continue`, or `panic!`), keeping all bound variables in scope afterward without extra indentation.

## 2. Why Does Rust Provide It?

Deeply nested `if let` pyramids obscure business logic. `let...else` and slice patterns eliminate nesting and bounds-check errors simultaneously.

## 3. When Should I Use It?

- **`let...else`:** Validating inputs, extracting `[verb, args @ ..]` from tokens, unwrapping `Option`/`Result` with early `return Err(...)`.
- **`matches!`:** Concise predicates (`matches!(cmd, Command::Set { .. } | Command::Delete { .. })`) and assertions.
- **`#[non_exhaustive]`:** Public error and event enums in libraries so adding variants isn't a breaking semver change.

## 4. When Should I Avoid It?

- Avoid `let...else` when both success and failure branches have multi-line logic—use `match` instead.

## 5. Basic Syntax

```rust
let [verb, args @ ..] = tokens.as_slice() else {
    return Err(ParseError::EmptyInput);
};
let is_write = matches!(cmd, Command::Set { .. } | Command::Delete { .. });
```

## 6. Detailed Syntax

- **Range `@` sub-pattern:** `let Ok(ttl @ 1..=86_400) = raw.parse::<u64>() else { ... };`.
- **Slice exact & rest matching:** `[]`, `[only]`, `[first, second]`, `[first, rest @ ..]`.

## 7. Practical Examples

### [Repository Excerpt] Command Parser with `let...else` & Slice Patterns (`lessons/28_advanced_pattern_matching/src/lib.rs#L17-L48`)

```rust
pub fn parse_command(line: &str) -> Result<Command, ParseError> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    let [verb, args @ ..] = tokens.as_slice() else {
        return Err(ParseError::EmptyInput);
    };

    match (verb.to_ascii_uppercase().as_str(), args) {
        ("PING", []) => Ok(Command::Ping(None)),
        ("PING", [msg]) => Ok(Command::Ping(Some((*msg).to_string()))),
        ("SET", [key, value, ttl_raw]) => {
            let Ok(ttl @ 1..=86_400) = ttl_raw.parse::<u64>() else {
                return Err(ParseError::InvalidTtl((*ttl_raw).to_string()));
            };
            Ok(Command::Set {
                key: (*key).to_string(),
                value: (*value).to_string(),
                ttl_secs: Some(ttl),
            })
        }
        // ...
        (other, _) => Err(ParseError::UnknownCommand(other.to_string())),
    }
}
```

## 8. Line-by-Line Explanation

1. `let [verb, args @ ..] = tokens.as_slice() else { return Err(...); };` — Binds `verb` and remaining slice `args` cleanly or exits on empty input.
2. `let Ok(ttl @ 1..=86_400) = ttl_raw.parse::<u64>()` — Parses and range-validates `ttl` in one pattern.

## 9. Common Mistakes

- **Non-diverging `else` in `let...else`:** Forgetting `return` / `break` / `continue` inside `else { ... }` fails to compile.
- **Using a refutable pattern in plain `let`:** `let Some(x) = opt;` fails with `E0005: refutable pattern in local binding`.

## 10. Compiler Errors and Solutions

- **`E0005: refutable pattern in local binding`**: Use `let Some(x) = opt else { return ...; };` or `if let`.

## 11. Best Practices

- Prefer `let...else` + early return over nested `match` / `if let` pyramids.
- Use `#[non_exhaustive]` on public library error enums.

## 12. Performance Considerations

- Slice patterns compile to simple length checks and pointer offsets with zero heap allocation.

## 13. Security Considerations

- Matching exact slice arities (`[key, value]`) and `@` numeric bounds (`1..=86_400`) rejects malformed protocol frames cleanly.

## 14. Production-Quality Usage

- **Beginner-friendly:** `if tokens.is_empty() { ... } let verb = tokens[0];`
- **Idiomatic:** `let [verb, args @ ..] = tokens.as_slice() else { ... };`
- **Production-ready:** `let...else` + slice patterns + `#[non_exhaustive]` error enums + comprehensive unit tests.

## 15. Related Topics

- [Control Flow & Pattern Matching](/topics/control-flow-and-matching)
- [Enums & Pattern Matching](/topics/enums-and-pattern-matching)

## 16. Official Rust Documentation

- [The Rust Book — Refutability](https://doc.rust-lang.org/book/ch19-02-refutability.html)
- [std::matches! Macro](https://doc.rust-lang.org/std/macro.matches.html)
