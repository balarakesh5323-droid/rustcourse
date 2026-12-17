// ============================================================================
// Lesson 09 — Collections and Their Useful Methods
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p collections
//
// Collections store groups of values. This lesson covers:
//
//   - Vec<T>: the growable list — push/pop, indexing vs get (Option!),
//     the three iteration forms (borrow / mutate / consume)
//   - String: a collection of characters, and the methods you use daily
//   - HashMap<K, V>: key-value storage — get/insert/remove, the entry API,
//     and why iteration order is random
//   - the iterator toolkit: map, filter, collect, enumerate, find, any/all,
//     take/skip... the methods that replace most manual loops
//   - a real-world capstone: a word-frequency counter
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::collections::HashMap;

fn main() {
    vectors();
    strings_are_collections();
    hashmaps();
    iterator_toolkit();
    real_world_word_count();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// Vec<T> — the growable list: the collection you'll reach for most.
fn vectors() {
    println!("== Vec<T>: the growable list ==");

    // Building:
    let mut stack = Vec::new();
    stack.push(1);
    stack.push(2);
    println!("stack after pushes: {stack:?}");

    let primes = vec![2, 3, 5, 7]; // vec! macro — the quick way
    println!(
        "primes: {primes:?} (len {}, is_empty: {})",
        primes.len(),
        primes.is_empty()
    );

    // Access — two tools with different personalities:
    //   primes[i]  PANICS if out of bounds (use when it "must" exist)
    //   .get(i)    returns Option (Lesson 07!) — panic-free by design
    println!("primes[0] = {}", primes[0]);
    match primes.get(10) {
        Some(v) => println!("get(10) = {v}"),
        None => println!("primes.get(10) -> None (no panic)"),
    }
    // println!("primes[10] = {}", primes[10]); // PANICS at runtime (exercise 1)

    // pop returns Option<T> — None once the Vec is empty:
    match stack.pop() {
        Some(n) => println!("pop -> {n}"),
        None => println!("pop -> None"),
    }

    // The three iteration forms — Lesson 05's ownership rules, again:
    let mut scores = vec![5, 9, 2, 7];

    for s in &scores {
        // 1. BORROW to read
        print!("read {s} ");
    }
    println!();

    for s in &mut scores {
        // 2. BORROW MUTABLY to change
        *s += 1;
    }
    println!("after +1: {scores:?}");

    let doubled: Vec<i32> = scores.into_iter().map(|s| s * 2).collect(); // 3. CONSUME
    // `scores` is GONE — the Vec moved into into_iter():
    // println!("{scores:?}"); // compile error: use of moved value (exercise 1)

    println!("into_iter -> doubled: {doubled:?}");

    // Everyday methods:
    println!("contains(12): {}", doubled.contains(&12));
    let mut sorted = doubled.clone(); // Clone — Lesson 06's derive!
    sorted.sort();
    println!("sorted: {sorted:?}");

    println!();
}

/// String — a growable, UTF-8 encoded sequence of characters.
/// It IS a collection; &str is a borrowed VIEW into one (Lesson 05).
/// These are the methods you'll use every single day.
fn strings_are_collections() {
    println!("== String: a collection of characters ==");

    let mut title = String::from("rust");
    title.push_str(" basics"); // append a &str
    title.push('!'); // append one character
    println!("{title} ({} bytes)", title.len());

    // Daily drivers:
    println!("contains(\"basics\"): {}", title.contains("basics"));
    println!(
        "to_uppercase: {} (title unchanged: {title})",
        title.to_uppercase()
    );
    println!("trim: \"{}\"", "  padded  ".trim());

    // The `+` operator appends — and MOVES the left side (Lesson 05!):
    let combined = title + " rules";
    // println!("{title}"); // compile error: `title` was moved (exercise 1)
    println!("combined: {combined}");

    // split -> an iterator of &str (parse_config in Lesson 08 used this):
    let csv = "alice,29,bob,35,carol,41";
    let fields: Vec<&str> = csv.split(',').collect();
    println!("split(','): {fields:?}");

    // UTF-8: len() counts BYTES, chars() counts CHARACTERS:
    let mascot = "rust 🦀";
    println!(
        "\"{mascot}\" -> {} bytes, {} chars",
        mascot.len(),
        mascot.chars().count()
    );

    println!();
}

/// HashMap<K, V> — key-value storage. Not in the prelude: import it.
///
/// Lesson 05 used a HashMap<String, User> store; now the full toolkit,
/// including the ENTRY API — the idiomatic "update or insert" pattern.
fn hashmaps() {
    println!("== HashMap<K, V> ==");

    let mut ages: HashMap<String, u32> = HashMap::new();
    ages.insert(String::from("alice"), 29);
    ages.insert(String::from("bob"), 35);
    ages.insert(String::from("carol"), 41);
    println!("ages: {ages:?}");

    // get returns Option — and note: we look up with a &str even though
    // the keys are String (HashMap::get is smart about borrowing):
    match ages.get("alice") {
        Some(age) => println!("alice is {age}"),
        None => println!("alice not found"),
    }
    match ages.get("dave") {
        Some(age) => println!("dave is {age}"),
        None => println!("dave not found"),
    }
    println!("contains_key(\"bob\"): {}", ages.contains_key("bob"));

    // get_mut — change a value in place, through a borrow (Lesson 05):
    if let Some(age) = ages.get_mut("bob") {
        *age += 1; // birthday!
    }
    println!("bob after birthday: {}", ages.get("bob").unwrap_or(&0));

    // remove — takes the value OUT of the map (you own it now):
    let gone = ages.remove("carol");
    println!("removed carol -> {gone:?}; {} entries left", ages.len());

    // Iteration order is NOT insertion order — it's effectively random:
    for (name, age) in &ages {
        print!("{name}={age} ");
    }
    println!("(order not guaranteed — sort when output must be stable)");

    // ENTRY API — "insert if missing, then update". The idiom behind
    // nearly every counting/grouping task you'll write:
    let mut scores: HashMap<&str, u32> = HashMap::new();
    for (name, points) in [("alice", 10), ("bob", 14), ("alice", 7)] {
        *scores.entry(name).or_insert(0) += points;
    }
    println!("scores via entry API: {scores:?}");
    // for age in ages.values_mut() { *age += 1; } // exercise 4

    println!();
}

/// ITERATOR METHODS — the toolkit that replaces most manual loops.
///
/// An iterator is a LAZY sequence of values: methods chain onto each other
/// and nothing runs until a terminal method (collect, sum, count, find...)
/// asks for the results. Chained pipelines are the Rust style.
fn iterator_toolkit() {
    println!("== The iterator toolkit ==");

    let numbers = vec![4, 8, 15, 16, 23, 42];

    // map — transform each element:
    let squares: Vec<i32> = numbers.iter().map(|n| n * n).collect();
    println!("map (square):    {squares:?}");

    // filter — keep only what passes the test:
    let big: Vec<i32> = numbers.iter().copied().filter(|n| *n > 16).collect();
    // (.copied() turns an iterator of &i32 into one of i32 — fine for Copy types)
    println!("filter (> 16):   {big:?}");

    // Chained — one pipeline, no temporary variables:
    let big_squares: Vec<i32> = numbers.iter().map(|n| n * n).filter(|n| *n > 100).collect();
    println!("map then filter: {big_squares:?}");

    // enumerate — index + value together:
    for (i, n) in numbers.iter().enumerate() {
        print!("{i}:{n} ");
    }
    println!();

    // Questions about a collection — find / any / all / count:
    println!(
        "find (>= 16):    {:?}",
        numbers.iter().find(|n| **n >= 16).copied()
    );
    println!("any (> 40):      {}", numbers.iter().any(|n| *n > 40));
    println!("all (> 0):       {}", numbers.iter().all(|n| *n > 0));
    println!(
        "count (> 10):    {}",
        numbers.iter().filter(|n| **n > 10).count()
    );

    // Numeric summaries — sum / product / min / max:
    let sum: i32 = numbers.iter().sum();
    let product: i32 = numbers.iter().product();
    let min = numbers.iter().min().copied().unwrap_or(0);
    let max = numbers.iter().max().copied().unwrap_or(0);
    println!("sum: {sum}, product: {product}, min: {min}, max: {max}");

    // take / skip — slice a lazy sequence:
    let first_two: Vec<i32> = numbers.iter().copied().take(2).collect();
    let rest: Vec<i32> = numbers.iter().copied().skip(4).collect();
    println!("take(2): {first_two:?}, skip(4): {rest:?}");

    // collect — build MANY types from one iterator (Vec, String, HashMap):
    let initials: String = "rust is great"
        .split(' ')
        .map(|w| w.chars().next().unwrap_or('_'))
        .collect();
    println!("collect -> String: {initials:?}");

    let pairs: HashMap<&str, usize> = ["alpha", "beta", "gamma"]
        .into_iter()
        .map(|w| (w, w.len()))
        .collect();
    println!("collect -> HashMap: {pairs:?}");

    println!();
}

/// REAL-WORLD CAPSTONE — a word-frequency counter.
///
/// The classic, and genuinely useful: log analysis, search indexing, and
/// text mining all start from this shape. Every tool from this lesson in
/// one pipeline: split_whitespace, the entry API, collect, sort_by with a
/// closure (Lesson 08's quickstart, at work), and take.
fn real_world_word_count() {
    println!("== Real world: word frequency ==");

    let text = "rust runs fast rust is safe programs in rust are fast fast rust is safe rust";

    // 1. COUNT — split into words, accumulate with the entry API:
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("distinct words: {}", counts.len());
    // let total_words: u32 = counts.values().sum(); // exercise 6

    // 2. RANK — collect (word, count) pairs into a Vec and sort by count,
    //    DESCENDING (b compared to a).
    //
    //    Ties? HashMap order is random, so add a secondary sort by word
    //    (then_with) to make the output deterministic — a real-world
    //    detail people forget.
    let mut ranked: Vec<(&str, u32)> = counts.iter().map(|(w, c)| (*w, *c)).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    // 3. REPORT — the top 3:
    println!("top words:");
    for (word, count) in ranked.iter().take(3) {
        println!("  {word}: {count}");
    }

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_hashmap_and_entry_counts() {
        let mut counts: HashMap<&str, u32> = HashMap::new();
        for word in ["rust", "safe", "rust"] {
            *counts.entry(word).or_insert(0) += 1;
        }
        assert_eq!(counts.get("rust"), Some(&2));

        let lengths: HashMap<&str, usize> = ["axum", "tokio"]
            .into_iter()
            .map(|k| (k, k.len()))
            .collect();
        assert_eq!(lengths.get("tokio"), Some(&5));
    }
}
