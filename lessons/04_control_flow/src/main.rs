// ============================================================================
// Lesson 04 — Control Flow
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p control_flow
//
// Rust's control flow:
//   - `if` / `else if` / `else`  — conditions must be a real `bool`
//   - `match`                    — exhaustive pattern matching (supercharged switch)
//   - `loop` / `while` / `for`   — three loops, each with its own personality
//   - labels                     — break/continue targeting a specific loop
//
// Plus real-world `match` applications: comparing strings, searching for
// matching strings, and matching on enums.
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

fn main() {
    if_else();
    match_basics();
    the_loop_keyword();
    while_loops();
    for_loops();
    comparing_strings();
    finding_matching_strings();
    enum_matching();
    labels_and_breaks();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// `if` / `else if` / `else` — branching on a condition.
///
/// Rules that surprise newcomers:
///   - the condition MUST be a `bool`. There are no "truthy"/"falsy" values:
///     `if 1` or `if "yes"` do not compile — write `if n != 0`, `if !s.is_empty()`.
///   - branches are plain blocks `{ }` (no parentheses required).
///   - chains are tried top to bottom; the first true branch runs, the rest skip.
fn if_else() {
    println!("== if / else if / else ==");

    let score = 87;

    if score >= 90 {
        println!("{score} -> grade A");
    } else if score >= 80 {
        println!("{score} -> grade B");
    } else if score >= 70 {
        println!("{score} -> grade C");
    } else {
        println!("{score} -> needs improvement");
    }

    // `if` is an EXPRESSION (Lesson 03): assign its result when both
    // branches produce the same type.
    let can_vote = if 18 >= 18 { true } else { false };
    println!("18 >= 18 -> can_vote = {can_vote}");

    // These would NOT compile (uncomment at your own risk — exercise 1):
    // if 1 { println!("truthy integers don't exist"); }
    // if "yes" { println!("nor do truthy strings"); }

    println!();
}

/// `match` — pattern matching, Rust's supercharged `switch`.
///
/// Features:
///   - MUST be exhaustive: every possible value needs an arm (hence `_`).
///   - arms are tried top to bottom; the FIRST match wins — order matters.
///   - or-patterns (`1 | 5`), ranges (`0..=10`), destructuring (`(x, 0)`),
///     and guards (`(x, y) if x == y`) all work.
///   - `match` is an expression too: arms can produce values.
fn match_basics() {
    println!("== match ==");

    let day = 3;
    let mood = match day {
        1 | 5 => "busy",        // or-pattern: matches 1 OR 5
        2 | 3 | 4 => "working", // ...or several
        6 | 7 => "weekend",
        _ => "weird day", // `_` = catch-all, makes it exhaustive
    };
    println!("day {day} is a {mood} day");

    // Ranges with `..=` (inclusive):
    let temp = 31;
    let verdict = match temp {
        0..=10 => "freezing",
        11..=20 => "cold",
        21..=30 => "mild",
        _ => "hot",
    };
    println!("{temp}°C -> {verdict}");

    // Matching can destructure AND bind at the same time.
    // Note the arm order: specific patterns first, general ones last.
    let point = (2, 9);
    match point {
        (0, 0) => println!("origin"),
        (x, 0) => println!("on the x-axis at {x}"),
        (0, y) => println!("on the y-axis at {y}"),
        (x, y) if x == y => println!("on the diagonal: ({x}, {y})"), // guard
        (x, y) => println!("generic point ({x}, {y})"),
    }

    // Exercise 2: delete the `_ => "weird day"` arm above, run, and read
    // the "non-exhaustive patterns" error. Put it back when done.

    println!();
}

/// `loop` — runs forever UNTIL you `break` out of it.
///
/// Two superpowers:
///   - `break` can carry a value: `let result = loop { ... break value; };`
///     (the whole loop expression evaluates to that value),
///   - `continue` skips the rest of the current iteration.
fn the_loop_keyword() {
    println!("== loop ==");

    // Count to 10, then break out WITH a value:
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // loop evaluates to 20
        }
    };
    println!("counter reached {counter}; loop returned {result}");

    // Sum the odd numbers 1..=5 using loop + continue:
    let mut n = 0;
    let mut sum = 0;
    loop {
        n += 1;
        if n > 5 {
            break; // plain break, no value
        }
        if n % 2 == 0 {
            continue; // skip even numbers
        }
        sum += n;
    }
    println!("sum of odd 1..=5 = {sum}");

    println!();
}

/// `while` — loops as long as a condition is true.
///
/// The condition is checked BEFORE each iteration, so the body may run
/// zero times. Use it when you don't know the iteration count up front.
fn while_loops() {
    println!("== while ==");

    // Classic countdown:
    let mut countdown = 5;
    while countdown > 0 {
        println!("  {countdown}...");
        countdown -= 1; // forget this line and you loop forever!
    }
    println!("  liftoff!");

    // DANGER: a condition that never changes = infinite loop.
    // Uncomment and run (exercise 3), then stop it with Ctrl+C:
    // let mut stuck = 0;
    // while stuck < 3 {
    //     println!("stuck = {stuck}"); // stuck never changes -> forever
    // }

    println!();
}

/// `for` — the loop you'll use 90% of the time.
///
/// - Iterates a range: `0..5` is EXCLUSIVE of 5; `0..=5` includes it.
/// - Works over arrays, strings, and anything iterable.
/// - Range chains: `.rev()`, `.step_by(n)`, and `.enumerate()` for indexes.
fn for_loops() {
    println!("== for ==");

    print!("0..5        ->");
    for i in 0..5 {
        print!(" {i}");
    }
    println!();

    print!("0..=5       ->");
    for i in 0..=5 {
        print!(" {i}");
    }
    println!();

    print!("(0..5).rev()      ->");
    for i in (0..5).rev() {
        print!(" {i}");
    }
    println!();

    print!("(0..10).step_by(3) ->");
    for i in (0..10).step_by(3) {
        print!(" {i}");
    }
    println!();

    // `for` over a collection — `.enumerate()` yields (index, item):
    let langs = ["Rust", "TypeScript", "Python"];
    for (i, lang) in langs.iter().enumerate() {
        println!("  {}. {lang}", i + 1);
    }

    // Nested loops — a tiny multiplication table:
    println!("  multiplication table (1..=3):");
    for a in 1..=3 {
        for b in 1..=3 {
            print!(" {:>2}", a * b);
        }
        println!();
    }

    println!();
}

/// Comparing strings — equality, case sensitivity, and content checks.
///
/// - `==` compares CONTENT character by character, not memory addresses.
/// - `String` and `&str` compare with each other fine — no conversion or
///   dereferencing needed: `my_string == "literal"` just works.
/// - Comparison is case-SENSITIVE. For case-insensitive equality,
///   normalize both sides first with `.to_lowercase()`.
/// - Content queries: `.contains()`, `.starts_with()`, `.ends_with()`.
fn comparing_strings() {
    println!("== Comparing strings ==");

    let a = String::from("rust");
    let b = "rust"; // &str literal — compares fine against a String
    let c = String::from("Rust");

    println!("a == b  (String vs &str)           -> {}", a == b);
    println!(
        "a == c  ('rust' vs 'Rust')         -> {}  <- case matters!",
        a == c
    );
    println!(
        "a.to_lowercase() == c.to_lowercase() -> {}",
        a.to_lowercase() == c.to_lowercase()
    );

    let sentence = String::from("Rust is fast and safe");
    println!("contains \"fast\"?    {}", sentence.contains("fast"));
    println!("starts_with \"Rust\"? {}", sentence.starts_with("Rust"));
    println!("ends_with \"safe\"?   {}", sentence.ends_with("safe"));

    println!();
}

/// Finding matching strings — exact search, pattern search, and counting,
/// all with plain `for` + `if` + `match` (the control flow from this lesson).
///
/// (A future lesson introduces closures, which shrink these searches to a
/// one-liner with `.position()` / `.filter()`. Until then, loops do it all.)
fn finding_matching_strings() {
    println!("== Finding matching strings ==");

    let names = ["Alice", "bob", "Charlie", "andy", "Bob"];

    // 1. Exact match — find the FIRST occurrence and remember its index:
    let target = "Charlie";
    let mut found_at = None; // Option<usize> — inferred from the assignment below
    for (i, name) in names.iter().enumerate() {
        if *name == target {
            found_at = Some(i);
            break; // stop at the first match
        }
    }
    match found_at {
        Some(i) => println!("'{target}' found at index {i}"),
        None => println!("'{target}' not found"),
    }

    // 2. Pattern match — every name starting with 'a' or 'A'
    //    (case-insensitive: normalize first, then check the prefix):
    print!("names starting with 'a':");
    for name in &names {
        if name.to_lowercase().starts_with('a') {
            print!(" {name}");
        }
    }
    println!();

    // 3. Counting matches — how many names are exactly 5 characters long?
    let mut count = 0;
    for name in &names {
        if name.len() == 5 {
            count += 1;
        }
    }
    println!(
        "{count} of the {} names have exactly 5 characters",
        names.len()
    );

    println!();
}

/// An `enum` defines a type that is ONE OF several named variants — and
/// each variant may carry its own data.
///
/// This is Rust's "sum type": a value of type `Event` IS a Click OR a
/// KeyPress OR a Scroll OR a Quit — never two at once, never anything else.
enum Event {
    Click { x: i32, y: i32 }, // struct-style variant (named fields)
    KeyPress(char),           // tuple-style variant
    Scroll(i32),              // tuple-style variant
    Quit,                     // plain variant, no data
}

/// Enums + `match` — the combination Rust is famous for.
///
/// `match` on an enum:
///   - destructures each variant, binding its data to FRESH variables
///     that exist only inside that arm,
///   - is EXHAUSTIVE: forget a variant and the code won't compile,
///   - supports literal patterns (`KeyPress('q')`) — and since the first
///     matching arm wins, specific patterns must come before general ones.
fn enum_matching() {
    println!("== Enum matching ==");

    let events = [
        Event::Click { x: 10, y: 20 },
        Event::KeyPress('q'),
        Event::KeyPress('a'),
        Event::Scroll(-3),
        Event::Quit,
    ];

    for event in &events {
        let description = match event {
            Event::Click { x, y } => format!("click at ({x}, {y})"),
            Event::KeyPress('q') => "key 'q' pressed — the quit key?".to_string(),
            Event::KeyPress(key) => format!("key press: {key}"),
            Event::Scroll(lines) => {
                let lines = *lines;
                if lines > 0 {
                    format!("scroll up {lines} line(s)")
                } else {
                    format!("scroll down {} line(s)", -lines)
                }
            }
            Event::Quit => "quit".to_string(),
        };
        println!("  {description}");
    }

    // Exercise: delete ANY arm above and the compiler refuses to build with
    // "non-exhaustive patterns" — it tells you exactly what you missed.

    // `Option<T>` is an enum too — `Some(value)` or `None`. You matched on
    // it in "Finding matching strings" above; here it is in the small:
    let maybe_value: Option<i32> = Some(7);
    match maybe_value {
        Some(v) => println!("Some({v}) — a value is present"),
        None => println!("None — nothing present"),
    }

    println!();
}

/// Labels — name a loop so `break`/`continue` can target a SPECIFIC loop.
///
/// Without a label, `break` always exits the innermost loop. With labels
/// (`'outer: for ...`), `break 'outer` escapes nested loops in one step.
fn labels_and_breaks() {
    println!("== Labels ==");

    let mut found = None;

    'outer: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 6 {
                found = Some((i, j));
                break 'outer; // exit BOTH loops at once
            }
        }
    }

    match found {
        Some((i, j)) => println!("first i*j == 6 found at ({i}, {j})"),
        None => println!("no pair found"),
    }

    // Exercise 5: change the target to `i * j == 5` and re-run — with the
    // label you still exit cleanly; without it you'd only leave the inner
    // loop and keep searching. Try removing `'outer:` / `break 'outer` too.

    println!();
}
