// ============================================================================
// Lesson 08 — Option and Result, in depth
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p option_and_result
//
// Lesson 07 met Option and Result. This lesson is their home:
//
//   - closures (the 5-minute version — Option/Result methods need them)
//   - writing functions that RETURN Option (API design)
//   - combinators: map, filter, unwrap_or_else, and_then, ok_or, ok
//   - custom error types — real apps don't return std's error types
//   - error handling philosophy: panic! (bugs) vs Result (expected
//     failures), and a `main()` that returns Result — failures propagate
//     to the top, no `unwrap` in sight
//   - `?` chains with map_err / ok_or_else, and a config parser that
//     uses everything at once
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::num::ParseIntError;

/// This lesson's `main()` RETURNS A RESULT — the top-level error-handling
/// pattern. If anything fails, `?` propagates it here and Rust prints
/// `Error: ...` and exits with code 1. No `unwrap` anywhere in sight.
fn main() -> Result<(), ConfigError> {
    closures_quickstart();
    option_as_api();
    option_combinators();
    custom_error_types();
    error_handling()?; // failures here propagate straight to the top
    real_world_app();

    println!("\nLesson complete — now open README.md and try the exercises!");
    Ok(()) // the happy path
}

/// CLOSURES — the five-minute version (a full lesson comes later).
///
/// A closure is an anonymous function: `|params| expression`. You can bind
/// it to a name and pass it around. Option and Result methods take them
/// constantly (`.map`, `.filter`, `.unwrap_or_else`), so you need this much
/// right now.
fn closures_quickstart() {
    println!("== Closures (quickstart) ==");

    let double = |x| x * 2; // types inferred: |i32| -> i32
    println!("double(21)        = {}", double(21));

    let add = |a: i32, b: i32| -> i32 { a + b }; // annotate when inference isn't enough
    println!("add(2, 3)         = {}", add(2, 3));

    // Closures are values — pass them to functions like any other value:
    println!("apply(double, 5)  = {}", apply(double, 5));

    println!();
}

fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

/// WHEN should a function return `Option`?
///
/// When "no value" is a NORMAL, expected outcome — not an error:
/// searching, lookups, optional fields. You've consumed Option APIs all
/// course long (`HashMap::get`, `Vec::get`, `Vec::pop`). Now write one.
fn option_as_api() {
    println!("== Option as an API ==");

    let names = vec![String::from("alice"), String::from("bob")];

    // Returns Some(&String) when found, None otherwise. Note it returns a
    // BORROW — the Vec keeps owning its data (Lesson 05).
    match find_name(&names, "bob") {
        Some(name) => println!("find_name(\"bob\")   -> Some({name})"),
        None => println!("find_name(\"bob\")   -> None"),
    }

    // The CALLER decides what None means — a default, an error, a skip:
    let guest = String::from("guest");
    let display = find_name(&names, "carol").unwrap_or(&guest);
    println!("find_name(\"carol\") -> unwrap_or(guest) -> \"{display}\"");

    println!();
}

/// `'a` is a LIFETIME annotation — don't worry about the syntax yet.
/// It just promises: "the reference I return lives as long as the `names`
/// borrow." Full lifetime lesson later; copy this pattern for now.
fn find_name<'a>(names: &'a Vec<String>, target: &str) -> Option<&'a String> {
    for name in names {
        if name == target {
            return Some(name); // early return — Lesson 03
        }
    }
    None // trailing expression — Lesson 03
}

/// COMBINATORS — the toolbox that makes Option (and Result) compose.
/// Instead of unwrapping and matching by hand, you chain small steps.
fn option_combinators() {
    println!("== Option combinators ==");

    // .map — transform the value INSIDE, only if there is one:
    let age: Option<i32> = Some(27);
    let decade = age.map(|a| a / 10 * 10);
    println!("Some(27).map(|a| a / 10 * 10)   -> {decade:?}");

    // .filter — keep the value only if it passes a test:
    let score: Option<i32> = Some(-5);
    let valid = score.filter(|s| *s >= 0);
    println!("Some(-5).filter(|s| *s >= 0)    -> {valid:?}");

    // .unwrap_or_else — compute the fallback LAZILY, only for None:
    let missing: Option<i32> = None;
    let value = missing.unwrap_or_else(slow_default);
    println!("None.unwrap_or_else(slow_default) -> {value}");

    // .and_then — chain steps that each return Option, without nesting:
    let input: Option<&str> = Some("42");
    let parsed = input.and_then(|s| s.parse::<i32>().ok());
    println!("Some(\"42\").and_then(parse + ok)  -> {parsed:?}");

    // FLIPPING between the two enums:
    let maybe: Option<i32> = Some(7);
    println!(
        "Some(7).ok_or(\"missing\")         -> {:?}",
        maybe.ok_or("missing")
    );

    let broken: Result<i32, ParseIntError> = "abc".parse();
    println!("\"abc\".parse().ok()               -> {:?}", broken.ok());

    println!();
}

fn slow_default() -> i32 {
    println!("  (slow_default ran — unwrap_or_else is lazy, only for None)");
    -1
}

/// CUSTOM ERROR TYPES — what real apps do with Result.
///
/// Toolkit review first:
///   - `?`                          propagate Err upward (Lesson 07)
///   - `.unwrap_or_else(|e| ...)`   lazy recovery from Err
///   - `.expect("msg")`             panic with YOUR message — only for
///                                  failures that are BUGS, not data
///   - `.ok()`                      throw away the error, keep Option
///
/// But std errors (like `ParseIntError`) describe MECHANICS, not your
/// app's meaning. Real code defines its own error enum, converts foreign
/// errors into it with `.map_err`, and propagates with `?`.
fn custom_error_types() {
    println!("== Custom error types ==");

    // Toolkit in one breath:
    let ok_result: Result<i32, ConfigError> = Ok(1);
    println!(
        "expect on Ok      -> {}",
        ok_result.expect("this Ok can't fail")
    );

    let bad_result: Result<i32, ConfigError> = Err(ConfigError::Empty);
    let recovered = bad_result.unwrap_or_else(|e| {
        println!("  recovering from {e:?} with a default");
        -1
    });
    println!("unwrap_or_else    -> {recovered}");

    // Now the main event — `parse_config()` below (the capstone function)
    // uses the whole toolkit: ok_or_else + `?`, map_err + `?`, match on
    // Option, early returns, and a custom error type with describe().
    println!("(parse_config below uses the whole toolkit in one function)");
    println!();
}

/// ERROR-HANDLING PHILOSOPHY — Rust's two ways to say "something went wrong."
///
///   panic! / assert!  -> BUGS: an invariant was violated, the program is
///                        in an impossible state. Stop loudly.
///   Result / `?`      -> EXPECTED failures: bad input, missing file,
///                        network down. Failures are DATA for the caller.
///
/// The top-level pattern: this lesson's `main()` returns Result, so any
/// `?` chain that fails propagates all the way up — Rust prints
/// `Error: ...` and exits with code 1, the way real CLIs behave.
fn error_handling() -> Result<(), ConfigError> {
    println!("== Error handling: panic vs expected failure ==");

    // assert! — "this MUST hold; if not, it's a bug, not bad data":
    let retries = 3;
    assert!(retries < 10, "retry count exploded — that's a bug");
    println!("assert!(retries < 10) held — no panic");

    // panic! — stops the program immediately. Uncomment and run to see
    // the panic message and the nonzero exit code (exercise 7):
    // panic!("unreachable state reached — bugs, not data, go here");

    // The `?` chain: load_port CAN fail, but this function doesn't decide
    // what to do about it — it propagates. main() handles the outcome.
    let loaded = load_port("9090")?; // Ok -> keep going
    println!("load_port(\"9090\")? -> {loaded}");

    // ...and the same call with the failure path handled LOCALLY:
    match load_port("99999") {
        Ok(p) => println!("load_port(\"99999\") -> Ok({p})  (unexpected!)"),
        Err(e) => println!("load_port(\"99999\") -> Err: {}", e.describe()),
    }

    println!();
    Ok(())
}

/// A tiny loader: turns a foreign error (ParseIntError) into OUR error
/// type with map_err — then the CALLER's `?` finishes the job.
fn load_port(raw: &str) -> Result<u16, ConfigError> {
    raw.parse::<u16>()
        .map_err(|_| ConfigError::InvalidPort(raw.to_string()))
}

/// The app's OWN error type: what can go wrong, in the app's language.
/// Each variant carries the context a human needs to fix it.
#[derive(Debug)]
enum ConfigError {
    Empty,
    BadFormat(String),
    InvalidPort(String),
    UnknownFlag(String),
}

/// ERRORS ARE DATA — each variant carries context (the offending line,
/// port, flag), and `describe()` turns it into a human-readable message.
/// Note the exhaustive match: add a variant later and the compiler will
/// point you right here.
impl ConfigError {
    fn describe(&self) -> String {
        match self {
            ConfigError::Empty => "config line is empty".to_string(),
            ConfigError::BadFormat(line) => {
                format!("expected host:port[:debug], got \"{line}\"")
            }
            ConfigError::InvalidPort(port) => {
                format!("\"{port}\" is not a valid port (0..=65535)")
            }
            ConfigError::UnknownFlag(flag) => {
                format!("unknown flag \"{flag}\" (expected true/false)")
            }
        }
    }
}

/// The parsed result of one config line: "host:port:debug".
struct Config {
    host: String,
    port: u16,
    debug: bool,
}

/// THE CAPSTONE — one function using Option, Result, `?`, map_err,
/// ok_or_else, and early returns together. This is the shape of real
/// parsing/validation code you'll write (and read) constantly.
///
/// Walkthrough, step by step:
fn parse_config(line: &str) -> Result<Config, ConfigError> {
    // 1. Plain early return for the simplest failure.
    if line.trim().is_empty() {
        return Err(ConfigError::Empty);
    }

    // `split` gives an iterator; `.next()` yields Option<&str> — a part
    // might be MISSING. That's Option doing its job.
    let mut parts = line.split(':');

    // 2. host: first part, must be non-empty. Three tools on one line:
    //      .filter(...)    narrow the Option (drop empty strings)
    //      .ok_or_else(...) FLIP Option -> Result (None becomes Err)
    //      ?               return early if Err
    let host = parts
        .next()
        .filter(|h| !h.is_empty())
        .ok_or_else(|| ConfigError::BadFormat(line.to_string()))?;

    // 3. port: second part must exist AND parse as u16.
    let port_str = parts
        .next()
        .ok_or_else(|| ConfigError::BadFormat(line.to_string()))?;

    // `.map_err(|_| ...)` converts the FOREIGN error (ParseIntError) into
    // OUR error type, then `?` propagates it. The `|_|` ignores the
    // original because we replace it with a clearer message.
    let port: u16 = port_str
        .parse::<u16>()
        .map_err(|_| ConfigError::InvalidPort(port_str.to_string()))?;

    // 4. debug flag: optional, defaults to false. Sometimes plain match
    //    on Option is still the clearest tool — note the literal patterns.
    let debug = match parts.next() {
        Some("true") => true,
        Some("false") => false,
        Some(other) => return Err(ConfigError::UnknownFlag(other.to_string())),
        None => false, // missing flag -> default
    };

    Ok(Config {
        host: host.to_string(),
        port, // shorthand: field `port` <- variable `port`
        debug,
    })
}

/// REAL-WORLD SHAPE — an "app startup" that loads config lines (imagine
/// they came from a file or environment variables), parses each one, and
/// reports which services started. Errors are data, handled — not crashes.
fn real_world_app() {
    println!("== Real world: app startup ==");

    let config_lines = [
        "localhost:8080:true", // good
        "example.com:443",     // good, debug defaults to false
        "",                    // empty -> Empty
        "localhost",           // no port part -> BadFormat
        "db:99999:false",      // 99999 > u16::MAX -> InvalidPort
        "web:80:maybe",        // bad flag -> UnknownFlag
    ];

    let mut started = 0;
    for line in config_lines {
        match parse_config(line) {
            Ok(cfg) => {
                println!(
                    "  [{line}] -> started {}:{} (debug: {})",
                    cfg.host, cfg.port, cfg.debug
                );
                started += 1;
            }
            // Errors are data: describe() reads the variant's payload and
            // explains what went wrong (and with what).
            Err(e) => println!("  [{line}] -> failed: {}", e.describe()),
        }
    }

    println!("{started} of {} services started", config_lines.len());
    println!();
}
