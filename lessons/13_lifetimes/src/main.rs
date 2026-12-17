// ============================================================================
// Lesson 13 — Lifetimes: References and the Grammar of "How Long"
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p lifetimes
//
// Lesson 05 promised that references never dangle. Lesson 08 wrote
// `find_name<'a>(...)` and said "don't worry about the syntax yet".
// This lesson pays that debt:
//
//   - WHY lifetimes exist: dangling references, caught at compile time
//   - The GRAMMAR: what `<'a>` and `&'a` mean — and what they do NOT do
//     (annotations change nothing at runtime)
//   - Elision: why you almost never have to write them
//   - The classic case that forces them: two inputs, one output
//   - `'static`: data that lives as long as the program
//   - Structs that hold references: `Excerpt<'a>`
//   - Capstone: a config parser handing back borrowed slices
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

fn main() {
    why_lifetimes();
    reading_the_grammar();
    elision();
    longest_case();
    static_lifetime();
    structs_with_lifetimes();
    capstone_config_parser();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// WHY LIFETIMES EXIST — Lesson 05's golden rule 2, enforced.
///
/// "References never outlive the value they point to." The compiler has
/// to CHECK that — and a LIFETIME is its bookkeeping for "how long".
fn why_lifetimes() {
    println!("== Why lifetimes exist ==");

    // The classic dangling pattern — the compiler REFUSES to build it.
    // Uncomment and read (exercise 1):
    //
    // fn dangling<'a>() -> &'a str {
    //     let s = String::from("bye");
    //     &s // `s` is DROPPED the moment this function returns
    // }
    // -> error[E0515]: cannot return reference to local variable `s`
    //
    // Lifetime annotations are the compiler's ledger for exactly this:
    // every reference gets a lifetime, and the compiler proves — at
    // compile time — that none of them outlives the data underneath.
    //
    // The other half of the story: annotations NEVER change how long
    // anything lives. `&'a str` doesn't extend `s`; it only promises
    // "this reference is valid for at least 'a". Zero runtime cost —
    // pure compile-time bookkeeping (Lesson 10's zero-cost rule).

    println!();
}

/// READING THE GRAMMAR — Lesson 08's `find_name`, now decoded.
///
///     fn find_name<'a>(names: &'a Vec<String>, target: &str) -> Option<&'a String>
///
///   `<'a>`    — a LIFETIME PARAMETER on the function, like a generic
///               parameter but over "how long" instead of "what type".
///   `&'a`     — "this borrow is valid for at least 'a".
///   `-> Option<&'a String>` — the promise that TIES the output to the
///               input: "whatever I return borrows from `names`".
///
/// `target: &str` has no annotation — elision (next section) covers it.
fn reading_the_grammar() {
    println!("== Reading the grammar: Lesson 08's find_name, decoded ==");

    let names = vec![String::from("alice"), String::from("bob")];
    match find_name(&names, "bob") {
        Some(name) => println!("find_name(\"bob\") -> Some({name})"),
        None => println!("not found"),
    }
    // `names` still owns everything — the returned &String is a VIEW:
    println!("names intact: {names:?}");

    println!();
}

/// ELISION — why you almost never write `<'a>` by hand.
///
/// The compiler fills lifetime parameters in automatically, via three
/// rules (applied in order):
///
///   1. Every ELIDED input reference gets its own lifetime parameter.
///   2. If there's exactly ONE input lifetime, it's assigned to EVERY
///      elided output lifetime.
///   3. If there are multiple input lifetimes and one is `&self`,
///      self's lifetime is assigned to every elided output.
///
/// When the rules can't decide, the code doesn't compile — and you
/// annotate by hand (the `longest` case, next section).
fn elision() {
    println!("== Elision: the compiler writes them for you ==");

    // Rule 2 at work — one input reference, one output, no annotation:
    // (elided form of `fn first_word<'a>(s: &'a str) -> &'a str`)
    let s = String::from("hello world");
    let first = first_word(&s);
    println!("first_word of \"{s}\" -> \"{first}\"");

    // Rule 3 at work — methods borrow from self automatically:
    // (elided form of `fn headline<'a>(&'a self) -> &'a str`)
    let article = Article {
        title: "Lifetimes, Demystified",
    };
    println!("headline: {}", article.headline());

    // The wall elision hits — two input references, ONE output. Which
    // input does the result borrow from? The compiler refuses to guess.
    // Uncomment and read (exercise 2):
    //
    // fn longest_unannotated(x: &str, y: &str) -> &str {
    //     if x.len() > y.len() { x } else { y }
    // }
    // -> error[E0106]: missing lifetime specifier

    println!();
}

/// THE CASE THAT FORCES ANNOTATIONS — two inputs, one output.
///
/// `longest` must say WHICH input the result borrows from. The answer:
/// BOTH — one shared `'a` ties x, y, and the return together, so the
/// result is only valid as long as the SHORTER input survives.
fn longest_case() {
    println!("== The case that forces annotations: longest ==");

    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        // Both borrows forced into the SAME 'a — bounded by string2's
        // (shorter) scope:
        result = longest(string1.as_str(), string2.as_str());
        println!("longest inside the block: {result}");
    }
    // `result` is tied to string2's scope — using it out here would
    // dangle. Uncomment to read the error (exercise 3):
    // println!("{result}"); // error: `string2` does not live long enough

    println!();
}

/// 'STATIC — the lifetime of the whole program.
///
/// `'static` means "this data lives AS LONG AS THE PROGRAM RUNS". It's a
/// BOUND ("at least the whole program"), not a duration you measure.
/// String literals are the canonical 'static data: they're baked into
/// the executable itself.
fn static_lifetime() {
    println!("== 'static: the whole-program lifetime ==");

    // Literals are &'static str — valid everywhere, forever:
    let s: &'static str = "I live as long as the program";
    println!("{s}");

    // You've been returning 'static data since Lesson 03:
    //     fn classify(n: i32) -> &'static str
    // ...because the strings it returned were literals. Now you know WHY.

    // Heap data is NEVER 'static — a String dies with its owner.
    // Uncomment and read (exercise 4):
    //
    // fn not_static() -> &'static str {
    //     let owned = String::from("temporary");
    //     owned.as_str() // `owned` dies when this function ends
    // }
    // -> error[E0515]: cannot return value referencing local variable `owned`
    //
    // And note the usual fix (exercise 4): RETURN OWNED DATA (`String`)
    // instead — sometimes the answer is ownership, not a cleverer
    // annotation.
    //
    // Where you'll MEET 'static in the wild: thread APIs. `thread::spawn`
    // requires everything a closure captures to be 'static — the deep
    // reason Lesson 12's `move` closures existed: a thread outlives the
    // function that spawned it, so it can only borrow program-lifetime
    // data or OWN its captures.

    println!();
}

/// A struct holding a REFERENCE must declare where that reference's
/// lifetime comes from — the same grammar as functions.
struct Excerpt<'a> {
    part: &'a str,  // a slice of `whole`
    whole: &'a str, // the full text it was cut from
}

impl<'a> Excerpt<'a> {
    fn new(whole: &'a str, start: usize, end: usize) -> Excerpt<'a> {
        Excerpt {
            part: &whole[start..end],
            whole,
        }
    }

    fn summary(&self) -> String {
        format!(
            "\"{}\" — taken from a {}-byte text",
            self.part,
            self.whole.len()
        )
    }
}

fn structs_with_lifetimes() {
    println!("== Structs that hold references ==");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = Excerpt::new(&novel, 0, 14);
    println!("{}", excerpt.summary());
    // `novel` still owns the text — the excerpt is just a VIEW into it:
    println!("novel intact: {novel:?}");

    // An Excerpt can't outlive the text it borrows. Uncomment the block
    // and read the error (exercise 5):
    //
    // let cut;
    // {
    //     let local = String::from("bye");
    //     cut = Excerpt::new(&local, 0, 2);
    // }
    // println!("{}", cut.summary()); // error: `local` does not live long enough

    println!();
}

/// One parsed config entry — both fields BORROW from the input string.
///
/// Compare Lesson 12's capstone: `Reading { sensor: &'static str }`
/// needed no lifetime parameter because its input was a literal (i.e.
/// 'static). Parsing a String input REQUIRES the annotation.
#[derive(Debug)]
struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

/// Split "key=value key=value ..." into borrowed pairs.
/// The signature says `Vec<Pair<'_>>` — the ANONYMOUS lifetime: "the
/// pairs borrow from the input; whatever we call that lifetime, I don't
/// need to name it".
fn parse_pairs(input: &str) -> Vec<Pair<'_>> {
    input
        .split(' ')
        .filter_map(|token| {
            let mut kv = token.split('=');
            let key = kv.next()?;
            let value = kv.next()?;
            Some(Pair { key, value })
        })
        .collect()
}

/// CAPSTONE — a config parser that hands back borrowed slices.
/// Closures and iterators from Lesson 12, lifetimes from this lesson.
fn capstone_config_parser() {
    println!("== Capstone: a config parser that borrows ==");

    let config = String::from("host=localhost port=8080 user=alice");

    // Parse — the pairs are VIEWS into `config`, not copies:
    let pairs = parse_pairs(&config);
    println!("parsed: {pairs:?}");

    // Look something up (Lesson 12's `find`, on lifetime-typed data):
    if let Some(port) = pairs.iter().find(|p| p.key == "port") {
        println!("port = {}", port.value);
    }

    // The input is still owned and fully usable — borrowing changed
    // nothing about ownership (Lesson 05):
    println!("config still ours: {config}");

    // Exercise 6: write `value_of` and use it here.
    // Exercise 7: convert the pairs to OWNED data — and ask when you'd
    // want that.

    println!();
}

/// Lesson 08's function, verbatim — now you know what it means.
/// (Yes, clippy would say `names.iter().find(...)` — Lesson 12! The loop
/// form is what Lesson 08 wrote; this lesson is about the SIGNATURE.)
#[allow(clippy::manual_find)]
fn find_name<'a>(names: &'a Vec<String>, target: &str) -> Option<&'a String> {
    for name in names {
        if name == target {
            return Some(name);
        }
    }
    None
}

/// The classic "first word" — elided form of `fn first_word<'a>(s: &'a str) -> &'a str`.
/// (And `split` itself returns borrowed `&str`s — Lesson 09 was already
/// living inside lifetime-annotated code.)
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or(s)
}

/// For the elision rule-3 demo: a method borrowing from `self`.
struct Article {
    title: &'static str,
}

impl Article {
    /// Elided form: `fn headline<'a>(&'a self) -> &'a str`.
    fn headline(&self) -> &str {
        self.title
    }
}

/// The classic: two input references, one output. One shared `'a` ties
/// them ALL together — the result is only valid as long as the shorter
/// input survives.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
