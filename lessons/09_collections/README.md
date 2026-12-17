# Lesson 09 — Collections and Their Useful Methods

## Concepts covered

| Concept | Key idea |
|---|---|
| `Vec<T>` | The growable list. `Vec::new()`, `vec![...]`, and `vec![value; count]` (repeat). |
| Indexing vs `get` | `v[i]` **panics** out of bounds; `.get(i)` returns `Option` — panic-free by design. |
| `push` / `pop` | Append / remove the last. `pop()` returns `Option<T>` (Lesson 07 callback). |
| Three iteration forms | `&v` borrow to **read**, `&mut v` to **change**, `v.into_iter()` to **consume** — Lesson 05's rules. |
| Vec methods | `len`, `is_empty`, `contains`, `sort`, `clone`. |
| `String` | A growable, UTF-8 character collection; `&str` is a borrowed view. `push`/`push_str` append; `+` **moves** the left side. |
| String methods | `contains`, `trim`, `to_uppercase` (returns a NEW String), `split` (iterator of `&str`), `chars()`, and `len()` counts **bytes**. |
| `HashMap<K, V>` | Key-value storage — import `std::collections::HashMap`. `insert` / `get` / `get_mut` / `remove` / `contains_key`. Iteration order is **random**. |
| Entry API | `*map.entry(k).or_insert(0) += 1` — "insert if missing, then update." The idiom behind counting/grouping. |
| Iterators | Lazy sequences of values; chain methods, a terminal call runs them. `map`, `filter`, `enumerate`, `take`, `skip`, `find`, `any`/`all`, `count`, `sum`/`product`/`min`/`max`, `collect`. |
| `collect` | Builds many types from one iterator: `Vec`, `String`, `HashMap`... |
| `sort_by` | Closure-based sort; `then_with` breaks ties deterministically. |

## Real-world notes

- Prefer `.get()` when an index might be invalid; use `[]` when it *must* exist (and let a panic be the bug report).
- The entry API is the idiom behind nearly every counting/grouping task — memorize `*map.entry(k).or_insert(0) += 1`.
- HashMap iteration order is random — sort (with `then_with` tie-breakers) whenever output must be deterministic.
- Iterator pipelines (`map` / `filter` / `collect`) are the Rust style; prefer them over manual index loops.
- `len()` on a `String` counts **bytes**, not characters — use `chars().count()` for the latter.

## Run it

From the repository root:

```bash
cargo run -p collections
```

(or press the run button next to `main` in RustRover)

## Exercises

1. **Panic vs Option vs move.** Three commented-out lines, three different
   failures:
   (a) uncomment `println!("primes[10] = {}", primes[10]);` in `vectors()`
   and watch the runtime panic — then comment it back;
   (b) uncomment the `scores` print after `into_iter()` and read the
   "value moved" compile error;
   (c) uncomment the `title` print after `title + " rules"` in
   `strings_are_collections()` — same lesson, different collection.
2. **Vec toolkit.** Build `let mut v = vec![7; 4];` (the repeat form),
   push three more values, call `.reverse()`, print. Then `.remove(0)`
   and print again — note what `remove` returns.
3. **Vowel counter.** Count the vowels in `"rust is great 🦀"` with
   `chars().filter(...).count()` (hint: `|c| "aeiou".contains(c)`).
4. **Everyone's birthday.** In `hashmaps()`, uncomment the `values_mut`
   line (or write it): increment every age by 1, then print the map.
   Why is the order random?
5. **One pipeline.** Compute the sum of the squares of all numbers greater
   than 10 in a single chained expression
   (`filter` → `map` → `sum`). Check: it should be 2774.
6. **Case-insensitive word count.** In `real_world_word_count()`, make the
   counting case-insensitive: lowercase each word before counting
   (`word.to_lowercase()` returns a `String`, so the map becomes
   `HashMap<String, u32>` and the `entry` call changes). Then uncomment
   the `total_words` line and print it. Compare the two outputs — and
   think about why `&str` keys were cheaper here.

## What's next

Lesson 10: traits and generics — shared behavior for any type (promised back in Lesson 06).