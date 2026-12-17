# Lesson 27 — Strings, Slices and References in Depth

Deep dive into heap allocation (`ptr`/`len`/`capacity`), UTF-8 char-boundary slicing, `&[T]` slice combinators, `Cow<'_, str>`, `std::fmt::Write`, and zero-allocation formatting. *(Builds on scalar/string basics in Lessons 02 & 05.)*

## Concepts Covered

- **`String` heap layout:** 3-word stack header (`ptr`, `len`, `capacity`); `String::with_capacity` avoids repeated reallocations.
- **UTF-8 char boundaries:** `s.char_indices()` locates safe slice indices; direct `&s[0..n]` panics if `n` lands inside a multi-byte sequence (`é`, `🦀`).
- **Slice windows & chunks:** `slice.windows(n)` and `slice.chunks(n)` operate directly on `&[T]` with zero allocation.
- **`Cow<'a, str>`:** Returns `Cow::Borrowed` when no mutation is needed and allocates `Cow::Owned` only on dirty inputs.
- **`write!` vs `format!`:** `std::fmt::Write` appends into a single reused `String` buffer without intermediate heap allocations.

## Good vs Bad Practices

- **Good:** Use `char_indices()` or `.get(a..b)` before slicing UTF-8 strings; pre-size buffers with `String::with_capacity`.
- **Bad:** Calling `s + &part` in a loop or `format!` inside hot serialization loops without reusing a buffer.

## Exercises

1. Add `escape_csv_cell(cell: &str) -> Cow<'_, str>` that borrows unmodified strings and quotes cells containing `,` or `"`.
2. Add `split_key_values(input: &str) -> Vec<(&str, &str)>` using `.split_once('=')`.
3. Inspect capacity growth by pushing 100 strings into `String::new()` vs `String::with_capacity(...)`.

## Official Documentation

- [Rust Standard Library — `String`](https://doc.rust-lang.org/std/string/struct.String.html)
- [Rust Standard Library — `std::borrow::Cow`](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
