---
id: collections-vec-string-hashmap
title: Collections — Vec<T>, String & HashMap<K, V>
shortDescription: Heap-allocated standard collections, the HashMap Entry API, UTF-8 String operations, deterministic sorting, and `BTreeMap`/`BTreeSet`.
category: types-and-data-structures
difficulty: beginner
tags:
  - Vec
  - String
  - HashMap
  - BTreeMap
  - entry
aliases:
  - Vec vs HashMap
  - collections
  - entry API
prerequisites:
  - ownership-and-borrowing
  - option-and-result-error-handling
related:
  - closures-and-iterators
  - rbac-authorization
projects:
  - 09_collections
lastUpdated: "2026-12-17"
officialDocs:
  - title: The Rust Book - Common Collections
    url: https://doc.rust-lang.org/book/ch08-00-common-collections.html
  - title: std::collections
    url: https://doc.rust-lang.org/std/collections/index.html
---

## 1. What Is It?

**Quick Explanation:** Rust's three workhorse heap collections are `Vec<T>` (contiguous growable array), `String` (UTF-8 growable byte buffer), and `HashMap<K, V>` (randomized hash table). For deterministic sorted keys/sets, `std::collections` provides `BTreeMap<K, V>` and `BTreeSet<T>`.

**Deep Dive:** Collections own their elements on the heap and drop them automatically when out of scope. `HashMap` uses SipHash 1-3 with a randomized per-run seed to defend against HashDoS attacks, meaning iteration order is intentionally non-deterministic—sort a collected `Vec` or use `BTreeMap`/`BTreeSet` (as Lessons 24 and 25 do for roles and permissions) when stable ordering matters.

## 2. Why Does Rust Provide It?

Standardizing contiguous `Vec<T>`, guaranteed-UTF-8 `String`, and HashDoS-resistant `HashMap` gives predictable memory ownership and O(1) amortized performance out of the box.

## 3. When Should I Use It?

- **`Vec<T>`:** Ordered lists, stacks (`push`/`pop`), batch buffers, small (< 20 item) scans.
- **`HashMap<K, V>`:** O(1) lookups by key, frequency counting (`.entry(k).or_insert(0)`), caches.
- **`BTreeMap<K, V>` / `BTreeSet<T>`:** Sorted output, range queries, deterministic API responses (RBAC permissions).

## 4. When Should I Avoid It?

- Avoid `Vec::remove(0)` in hot loops (O(n) shifts)—use `VecDeque::pop_front`.
- Avoid assuming `HashMap` preserves insertion order.

## 5. Basic Syntax

```rust
use std::collections::HashMap;

let mut scores: HashMap<&str, u32> = HashMap::new();
for (name, pts) in [("alice", 10), ("bob", 14), ("alice", 7)] {
    *scores.entry(name).or_insert(0) += pts;
}
```

## 6. Detailed Syntax

- **Pre-allocation:** `Vec::with_capacity(n)`, `HashMap::with_capacity(n)`, `String::with_capacity(n)`.
- **Borrow-based lookup:** `map.get("alice")` works on `HashMap<String, V>` because `String: Borrow<str>`.
- **Deterministic tie-break sort:** `ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));`.

## 7. Practical Examples

### [Repository Excerpt] Entry API & Deterministic Word Ranking (`lessons/09_collections/src/main.rs#L182-L186, L280-L287`)

```rust
let mut scores: HashMap<&str, u32> = HashMap::new();
for (name, points) in [("alice", 10), ("bob", 14), ("alice", 7)] {
    *scores.entry(name).or_insert(0) += points;
}

let mut ranked: Vec<(&str, u32)> = counts.iter().map(|(w, c)| (*w, *c)).collect();
ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
```

## 8. Line-by-Line Explanation

1. `*scores.entry(name).or_insert(0) += points;` — Looks up `name` once; inserts `0` if absent and returns `&mut u32`, which is dereferenced and incremented.
2. `b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0))` — Sorts by descending count (`b` vs `a`), breaking ties alphabetically by word (`a` vs `b`).

## 9. Common Mistakes

- **Double lookup + clone in `HashMap`:** Checking `if !map.contains_key(&k) { map.insert(k.clone(), v); }` hashes twice; use `entry`.
- **Unnecessary `.iter().map(...).collect()` (`09_collections/src/main.rs:280`):** When `counts` is no longer needed, `counts.into_iter().collect()` moves entries without extra mapping.
- **Double deref `**n` in iterator closures:** Calling `.copied()` before `.filter(|n| *n > 10)` avoids `**n`.

## 10. Compiler Errors and Solutions

- **`E0382: use of moved value` after `s1 + &s2`**: `String::add` takes `self` by value (`s1` moves); use `format!("{s1}{s2}")` if you need to keep `s1`.
- **`E0277: f64: Ord is not implemented` on `.sort()`**: Floats have `NaN`; use `vec.sort_by(|a, b| a.total_cmp(b))`.

## 11. Best Practices

- Use `with_capacity` when collection size is known ahead of time.
- Use `BTreeMap` / `BTreeSet` when deterministic JSON serialization or equality matters (Lessons 24–25).

## 12. Performance Considerations

- `Vec` contiguous layout is CPU-cache-friendly and often beats `HashMap` for tiny sets.
- `String::with_capacity` and `push_str` avoid repeated reallocations when building large outputs.

## 13. Security Considerations

- Rust's randomized `HashMap` hasher mitigates HashDoS collision attacks on user-supplied keys.
- Bound collection growth (`per_page.min(100)`, `DefaultBodyLimit`) when inputs come from HTTP requests.

## 14. Production-Quality Usage

- **Beginner-friendly:** `if map.contains_key(k) { ... } else { map.insert(k, 1); }`
- **Idiomatic:** `*map.entry(k).or_insert(0) += 1;`
- **Production-ready:** Pre-sized buffers (`with_capacity`), `into_iter()` ownership reuse, and `BTreeMap` / explicit tie-broken `sort_by` for deterministic APIs.

## 15. Related Topics

- [Closures & Iterators](/topics/closures-and-iterators)
- [RBAC Authorization](/topics/rbac-authorization)

## 16. Official Rust Documentation

- [The Rust Book — Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Rust Standard Library — `HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html)
