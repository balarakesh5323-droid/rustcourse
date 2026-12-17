// ============================================================================
// Lesson 03 — Functions
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p functions
//
// Rust functions:
//   - declared with `fn`, every parameter MUST be typed,
//   - the LAST expression (no trailing `;`) is the return value,
//   - understanding "statements vs. expressions" is the key to reading
//     almost all Rust code.
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

fn main() {
    basic_functions();
    statements_vs_expressions();
    returning_values();
    recursion();
    functions_as_values();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// Functions are declared with `fn`, a name, typed parameters in parentheses,
/// and an optional return type after `->`.
///
/// - Every parameter needs a type annotation (unlike `let` bindings).
/// - Omitting the return type means the function returns the unit type `()`.
/// - Order doesn't matter: `main` can call functions declared below it —
///   every helper in this file is defined after `main`.
fn basic_functions() {
    println!("== Basic functions ==");

    println!("{}", greet("Rustacean"));
    println!("add(3, 4)      = {}", add(3, 4));
    println!("largest(10, 7) = {}", largest(10, 7));
    println!();
}

fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon -> this expression is the return value
}

fn largest(a: i32, b: i32) -> i32 {
    if a > b { a } else { b } // `if`/`else` used as an expression (next section)
}

/// STATEMENTS vs. EXPRESSIONS — the single most important mental model in Rust.
///
/// - A STATEMENT performs an action and does NOT return a value.
///   Examples: `let` bindings, function calls used for side effects.
///   Statements end with `;` and evaluate to nothing.
/// - An EXPRESSION evaluates to a VALUE. Examples: literals, arithmetic,
///   function calls, `if`/`else`, and `{ ... }` blocks.
///
/// The gotcha that bites everyone once: a trailing `;` converts an
/// expression into a statement.
fn statements_vs_expressions() {
    println!("== Statements vs expressions ==");

    // Blocks are expressions: their value is the LAST expression,
    // written WITHOUT a semicolon:
    let y = {
        let x = 3; // statement — ends with `;`, produces no value
        x + 1 // expression — the value of this whole block is 4
    };
    println!("block {{ let x = 3; x + 1 }} evaluates to {y}");

    // `if`/`else` is an expression too — both branches must produce
    // the SAME type, and an `if` used as a value needs an `else`:
    let number = if 10 > 3 { 5 } else { 6 };
    println!("if as an expression -> {number}");

    // Exercise 1: add a `;` after `x + 1` above, then uncomment the next
    // line and read the error — `y` became `()`, not an integer:
    // let z = y + 1;

    // Exercise 2: uncomment the line below and read why an `if` without
    // `else` has type `()`:
    // let mood = if true { 1 };

    println!();
}

/// RETURN VALUES — trailing expression (implicit) vs. explicit `return`,
/// plus the "never" type `!`.
///
/// Convention: use the trailing expression for the normal result and
/// `return` only for early exits. The last line of a function almost never
/// needs the `return` keyword.
fn returning_values() {
    println!("== Returning values ==");

    println!("square(9)    = {}", square(9)); // implicit trailing expression
    println!("classify(-5) = {}", classify(-5)); // exits early via `return`
    println!("classify(5)  = {}", classify(5)); // normal trailing-expression exit

    // Exercise 4: uncomment the call below, run, and observe the panic.
    // `fail()` has the never type `!` — it does not return:
    // fail();

    println!();
}

fn square(x: i32) -> i32 {
    x * x // trailing expression, no `;` -> implicit return value
}

fn classify(n: i32) -> &'static str {
    if n < 0 {
        return "negative"; // early return: leave the function right now
    }
    "non-negative" // reached only if the early return didn't fire
}

// The never type `!` marks a function that NEVER returns normally —
// it panics, loops forever, or exits the process. `!` coerces to any type.
// Kept unused on purpose (hence the allow) for exercise 4.
#[allow(dead_code)]
fn fail() -> ! {
    panic!("boom! `fail()` never returns, so its type is `!`");
}

/// RECURSION — a function that calls itself.
///
/// Every recursive function needs a BASE CASE that stops the recursion.
/// Without one you'll crash with a stack overflow at runtime.
fn recursion() {
    println!("== Recursion ==");

    println!("factorial(5)  = {}", factorial(5)); // 5*4*3*2*1
    println!("fibonacci(10) = {}", fibonacci(10)); // 0,1,1,2,3,5,8,...
    println!();
}

fn factorial(n: u64) -> u64 {
    if n <= 1 {
        1 // base case — stop recursing
    } else {
        n * factorial(n - 1) // recursive case
    }
}

fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0, // base cases
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

/// BONUS — functions are VALUES.
///
/// A function's name can be stored in a variable, passed to another
/// function, or put in a collection, using the function pointer type
/// `fn(args) -> Ret`. (A later lesson introduces closures — a more
/// flexible version of the same idea.)
fn functions_as_values() {
    println!("== Functions as values (bonus) ==");

    let ops: [fn(i32, i32) -> i32; 3] = [add, largest, multiply];
    for op in ops {
        println!("op(6, 7) = {}", op(6, 7));
    }

    println!("apply(double, 21) = {}", apply(double, 21));
    println!();
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

fn double(x: i32) -> i32 {
    x * 2
}

/// Takes any function `fn(i32) -> i32` as a parameter and applies it.
fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}
