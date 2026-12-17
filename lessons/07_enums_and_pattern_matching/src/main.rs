// ============================================================================
// Lesson 07 — Enums and Pattern Matching
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p enums_and_pattern_matching
//
// Lesson 04 met `match` and a small enum. This lesson goes all the way:
//
//   - enum variants in all their shapes, with methods on enums
//   - pattern matching power tools: `@` bindings, tuple matching,
//     `if let`, `while let`
//   - `Option<T>` — Rust's replacement for null
//   - `Result<T, E>` — success-or-failure, and the `?` operator
//   - a real-world order state machine where illegal states simply
//     don't compile
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::num::ParseIntError;

fn main() {
    enum_basics();
    option_deep_dive();
    deeper_matching();
    result_and_question_mark();
    real_world_order_flow();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// An `enum` defines a type that is ONE OF several named variants.
/// Each variant can carry data in one of several shapes:
///
///   1. no data at all        -> Quit
///   2. tuple-style data      -> Write(String), ChangeColor(u8, u8, u8)
///   3. struct-style data     -> Move { x: i32, y: i32 }
///
/// A value of an enum type holds EXACTLY ONE variant at a time — that's
/// what makes it a "sum type": the value is the SUM of its possibilities.
enum Message {
    Quit,                    // (1) no data
    Move { x: i32, y: i32 }, // (3) struct-style
    Write(String),           // (2) tuple-style
    ChangeColor(u8, u8, u8), // (2) tuple-style, multiple fields
}

/// Enums can have methods too — `impl` works on any type (Lesson 06).
/// The classic shape: a `describe` method that `match`es on `self`,
/// with each arm destructuring one variant.
impl Message {
    fn describe(&self) -> String {
        match self {
            Message::Quit => "quit".to_string(),
            Message::Move { x, y } => format!("move to ({x}, {y})"),
            Message::Write(text) => format!("write \"{text}\""),
            Message::ChangeColor(r, g, b) => format!("color rgb({r}, {g}, {b})"),
        }
    }
}

fn enum_basics() {
    println!("== Enum basics: one type, several shapes ==");

    let messages = [
        Message::Quit,
        Message::Move { x: 10, y: 20 },
        Message::Write(String::from("hello rust")),
        Message::ChangeColor(255, 128, 0),
    ];

    for m in &messages {
        println!("  {}", m.describe());
    }

    // A variable of enum type holds exactly ONE variant at a time:
    let current = Message::Write(String::from("typing..."));
    match &current {
        Message::Write(text) => println!("currently: {text}"),
        _ => println!("something else"),
    }

    println!();
}

/// `Option<T>` — Rust's replacement for null.
///
/// It's an enum (lives in the prelude, no import needed):
///
///     enum Option<T> { Some(T), None }
///
/// In languages with `null`, ANY value might be nothing and you find out
/// at runtime — the "billion dollar mistake". In Rust, a value that might
/// be missing has type `Option<T>`, and the compiler forces you to handle
/// the `None` case — at compile time.
///
/// You've already met Option: `HashMap::get` (Lesson 05), `Vec::get`
/// (Lesson 04), search results, and `Vec::pop` (next section).
fn option_deep_dive() {
    println!("== Option<T> — no more null ==");

    let nickname: Option<String> = Some(String::from("Al"));
    let real_name: Option<String> = None;

    // 1. match — exhaustive, the always-available tool:
    match &nickname {
        Some(name) => println!("match:     hello, {name}"),
        None => println!("match:     nobody home"),
    }

    // 2. if let — one-sided shorthand: "when it's Some, bind it; otherwise
    //    just skip". (Full power tools in the next section.)
    if let Some(name) = &nickname {
        println!("if let:    hi, {name}");
    }
    if real_name.is_none() {
        println!("           (is_some()/is_none() also exist for simple checks)");
    }

    // 3. When you're SURE it's Some — these PANIC on None:
    let guaranteed: Option<i32> = Some(7);
    println!("unwrap:   {}", guaranteed.unwrap()); // panics with a generic message
    println!("expect:   {}", guaranteed.expect("guaranteed to be Some")); // panics with YOUR message

    // 4. When None is acceptable — provide a fallback instead of panicking:
    let score: Option<i32> = None;
    println!("unwrap_or: {}", score.unwrap_or(0)); // -> 0, no panic

    // 5. And matching remains the exhaustive, no-panics-possible way:
    match score {
        Some(s) => println!("match:     score is {s}"),
        None => println!("match:     no score yet"),
    }

    println!();
}

/// PATTERN MATCHING POWER TOOLS — the features that make `match` more than
/// a switch statement.
fn deeper_matching() {
    println!("== Pattern matching power tools ==");

    // 1. @ BINDINGS — match a pattern AND keep the matched value:
    let age = 27;
    match age {
        n @ 13..=19 => println!("{n}: teenager"),
        n @ 20..=35 => println!("{n}: young professional"),
        _ => println!("{age}: veteran"),
    }

    // 2. MATCHING COMBINED VALUES — destructure a tuple of Options in one
    //    step. Every combination gets its own arm; exhaustiveness still holds.
    let inbox: (Option<i32>, Option<i32>) = (Some(3), None);
    match inbox {
        (Some(a), Some(b)) => println!("both present: {a}, {b}"),
        (Some(a), None) => println!("only first: {a}"),
        (None, Some(b)) => println!("only second: {b}"),
        (None, None) => println!("inbox empty"),
    }

    // 3. IF LET — when you only care about ONE pattern:
    if let Some(n) = inbox.0 {
        println!("if let:    first slot holds {n}");
    }

    // 4. WHILE LET — loop WHILE a pattern matches. `Vec::pop()` returns
    //    Option<T> (None when empty), so this drains the stack:
    let mut stack = vec![1, 2, 3];
    while let Some(n) = stack.pop() {
        println!("while let: popped {n}");
    }
    println!("stack after draining: {stack:?}");

    println!();
}

/// The `?` operator: if the Result is `Err`, return that Err from THIS
/// function immediately; if `Ok`, hand over the inner value.
///
/// You'll see `?` in nearly every real Rust function — it's the match you
/// know, shrunk to one character.
fn parse_port(input: &str) -> Result<u16, ParseIntError> {
    let port = input.parse::<u16>()?; // Err? -> return early. Ok? -> port = value
    Ok(port) // wrap the success back up for the caller
}

/// `Result<T, E>` — success-or-failure, for operations that can fail:
/// parsing, file I/O, network calls... Also in the prelude:
///
///     enum Result<T, E> { Ok(T), Err(E) }
///
/// T is the success value, E the error type. Real code handles both sides
/// with match / if let, or propagates failures upward with `?`.
fn result_and_question_mark() {
    println!("== Result<T, E> and the ? operator ==");

    // "42".parse::<i32>() returns Result<i32, ParseIntError>:
    let good = "42".parse::<i32>();
    let bad = "abc".parse::<i32>();

    match good {
        Ok(v) => println!("\"42\".parse()  -> Ok({v})"),
        Err(e) => println!("\"42\".parse()  -> Err({e})"),
    }

    // unwrap_or — recover with a default instead of panicking:
    println!("\"abc\".parse().unwrap_or(0) -> {}", bad.unwrap_or(0));

    // The `?` operator in action (see parse_port above):
    match parse_port("8080") {
        Ok(port) => println!("parse_port(\"8080\") -> Ok({port})"),
        Err(e) => println!("parse_port(\"8080\") -> Err({e})"),
    }
    match parse_port("http") {
        Ok(port) => println!("parse_port(\"http\") -> Ok({port})"),
        Err(e) => println!("parse_port(\"http\") -> Err({e})  <- `?` returned this early"),
    }

    println!();
}

/// REAL-WORLD PATTERN — an order state machine: the shape of checkout
/// systems, delivery tracking, job queues, and workflow engines.
///
/// The enum makes ILLEGAL STATES UNREPRESENTABLE: an order is either
/// Pending, or Paid (with an amount), or Shipped (with tracking) — never
/// "Paid without an amount", never two states at once. The type system
/// enforces it at compile time.
enum Order {
    Pending,
    Paid {
        amount_cents: i64,
    },
    Shipped {
        carrier: String,
        tracking_code: String,
    },
    Delivered,
    Cancelled {
        reason: String,
    },
}

impl Order {
    /// &self — describe the current state (Lesson 06 methods, on an enum).
    fn describe(&self) -> String {
        match self {
            Order::Pending => "pending".to_string(),
            Order::Paid { amount_cents } => format!("paid ({amount_cents} cents)"),
            Order::Shipped {
                carrier,
                tracking_code,
            } => {
                format!("shipped via {carrier}, tracking {tracking_code}")
            }
            Order::Delivered => "delivered".to_string(),
            Order::Cancelled { reason } => format!("cancelled: {reason}"),
        }
    }

    /// Transitions are methods that VALIDATE the current state and return
    /// Result — a wrong-state transition is an Err, never a panic.
    ///
    /// Note the arms that assign `*self = ...` bind nothing from the
    /// pattern, so the borrow checker is happy (Lesson 05's rules still
    /// run the show).
    fn pay(&mut self, amount_cents: i64) -> Result<(), &'static str> {
        match self {
            Order::Pending => {
                *self = Order::Paid { amount_cents };
                Ok(())
            }
            _ => Err("order is not pending — cannot pay"),
        }
    }

    fn ship(&mut self, carrier: &str, tracking_code: &str) -> Result<(), &'static str> {
        match self {
            Order::Paid { .. } => {
                *self = Order::Shipped {
                    carrier: carrier.to_string(),
                    tracking_code: tracking_code.to_string(),
                };
                Ok(())
            }
            _ => Err("only paid orders can ship"),
        }
    }

    fn deliver(&mut self) -> Result<(), &'static str> {
        match self {
            Order::Shipped { .. } => {
                *self = Order::Delivered;
                Ok(())
            }
            _ => Err("only shipped orders can be delivered"),
        }
    }

    /// Or-patterns: several states share one outcome. This arm list is
    /// exhaustive — together they cover all five variants.
    fn cancel(&mut self, reason: &str) -> Result<(), &'static str> {
        match self {
            Order::Delivered | Order::Cancelled { .. } => Err("too late to cancel"),
            Order::Pending | Order::Paid { .. } | Order::Shipped { .. } => {
                *self = Order::Cancelled {
                    reason: reason.to_string(),
                };
                Ok(())
            }
        }
    }
}

fn real_world_order_flow() {
    println!("== Real world: order flow ==");

    let mut order = Order::Pending;
    println!("1. order created    -> {}", order.describe());

    // Paying works only from Pending:
    match order.pay(4_999) {
        Ok(()) => println!("2. payment accepted -> {}", order.describe()),
        Err(e) => println!("2. payment rejected -> {e}"),
    }

    // Trying to pay twice is rejected — the state machine says no:
    match order.pay(1) {
        Ok(()) => println!("3. second payment accepted"),
        Err(e) => println!("3. second payment rejected -> {e}"),
    }

    // if let for the happy path only (errors would be a bug here):
    if let Err(e) = order.ship("DHL", "TRK-42") {
        println!("4. shipping failed: {e}");
    }
    println!("4. shipped          -> {}", order.describe());

    match order.deliver() {
        Ok(()) => println!("5. {}", order.describe()),
        Err(e) => println!("5. delivery failed: {e}"),
    }

    // Cancelling a delivered order is too late:
    match order.cancel("changed my mind") {
        Ok(()) => println!("6. cancelled"),
        Err(e) => println!("6. cancel rejected  -> {e}"),
    }

    // A second order that takes the CANCEL path:
    let mut doomed = Order::Pending;
    match doomed.cancel("out of stock") {
        Ok(()) => println!("7. doomed order     -> {}", doomed.describe()),
        Err(e) => println!("7. {e}"),
    }

    println!();
}
