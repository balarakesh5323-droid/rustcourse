// ============================================================================
// Lesson 01 — Variables and Mutability
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p variables_and_mutability
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

fn main() {
    immutable_variables();
    mutable_variables();
    shadowing();
    constants();
    types_and_inference();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// In Rust, variables are IMMUTABLE by default.
///
/// Once you bind a value to a name with `let`, you cannot change that value.
/// Trying to reassign it is a compile-time error (not a runtime panic), so
/// whole classes of "someone changed this value by accident" bugs are
/// impossible.
fn immutable_variables() {
    println!("== Immutable variables ==");

    let x = 5;
    println!("x = {x}");

    // The next line would NOT compile:
    //
    //     x = 6;
    //     ^^------- cannot assign twice to immutable variable `x`
    //
    // Uncomment it yourself and see the error (that's exercise 1 in the README).
    // x = 6;

    println!("x is still {x}, because immutable variables can't be reassigned\n");
}

/// Adding `mut` in front of `let` makes the variable MUTABLE.
///
/// Only add `mut` when you actually need to change the value — otherwise keep
/// the default immutability. Rust will even warn you (with `unused_mut`) if
/// you declare `mut` but never mutate.
fn mutable_variables() {
    println!("== Mutable variables ==");

    let mut counter = 0;
    println!("counter starts at {counter}");

    counter = 10; // plain reassignment
    println!("after `counter = 10`          -> {counter}");

    counter += 10; // compound assignment
    println!("after `counter += 10`         -> {counter}");

    // `mut` works for any type, including strings:
    let mut greeting = String::from("Hello");
    greeting.push_str(", Rust!");
    println!("greeting is now: {greeting}\n");
}

/// Shadowing lets you redeclare a variable with the same name.
///
/// `let x = ...` again creates a NEW variable; the old one is no longer
/// visible. Unlike `mut`, shadowing:
///   - works WITHOUT `mut`,
///   - can change the variable's TYPE (e.g. i32 -> &str),
///   - can be used for transformations (parsing, converting units, ...).
fn shadowing() {
    println!("== Shadowing ==");

    let spaces = "   ";
    let original = spaces;
    let spaces = spaces.len(); // new `spaces` of type usize, not &str
    println!("'{original}' has length {spaces}");

    // Classic shadowing example: convert and transform in one place.
    let parsed = "42".parse::<i32>().unwrap(); // i32
    let parsed = parsed * 2; // still i32
    let parsed = parsed.to_string(); // now it's a String!
    println!("\"42\" -> parsed -> doubled -> stringified: {parsed}\n");
}

/// Constants are defined with `const` instead of `let`.
///
/// Rules for constants:
///   - the type MUST be annotated (no inference),
///   - they can be declared in any scope, including the global one,
///   - they are always immutable (no `mut const`),
///   - they are allowed to be computed at compile time from expressions.
///
/// By convention, constant names are SCREAMING_SNAKE_CASE.
fn constants() {
    println!("== Constants ==");

    const MAX_POINTS: u32 = 100_000; // underscores make big numbers readable
    println!("MAX_POINTS = {MAX_POINTS}");

    const SECONDS_PER_MINUTE: u64 = 60;
    const MINUTES_PER_HOUR: u64 = 60;
    const HOURS_PER_DAY: u64 = 24;

    const SECONDS_IN_A_DAY: u64 = SECONDS_PER_MINUTE * MINUTES_PER_HOUR * HOURS_PER_DAY;
    println!("seconds in a day (compile-time const) = {SECONDS_IN_A_DAY}\n");
}

/// Variables can be type-annotated, and the compiler usually infers the type.
///
/// - `i32` is the default integer type (there are also `u32`, `i64`, `isize`, ...).
/// - `f64` is the default floating-point type.
/// - Annotations use a colon: `let name: type = value;`
fn types_and_inference() {
    println!("== Types and inference ==");

    let age = 30; // inferred as i32 (the default integer type)
    let temperature: f64 = 21.5; // annotated as f64 (the default float type)
    let is_rust_fun: bool = true;
    let initial: char = 'R';

    // Arithmetic must operate on the SAME integer type:
    let sum = age + 12; // i32 + i32, fine
    // let bad = age + 12_i64; // would NOT compile: mismatched types i32 vs i64

    // Floats support the usual arithmetic operators:
    let celsius = 36.6;
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;

    println!(
        "{initial}: age {age} (+12 = {sum}), {temperature}°C = {fahrenheit:.1}°F, fun? {is_rust_fun}"
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn compile_time_const_and_shadowing() {
        const DAY_SECS: u64 = 60 * 60 * 24;
        assert_eq!(DAY_SECS, 86_400);

        let val = "21";
        let val: i32 = val.parse().expect("valid integer literal");
        let val = val * 2;
        assert_eq!(val, 42);
    }
}
