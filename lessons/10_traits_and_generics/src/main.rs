// ============================================================================
// Lesson 10 — Traits and Generics
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p traits_and_generics
//
// Traits define SHARED BEHAVIOR; generics let code work with ANY type.
// Together they are Rust's answer to "interfaces" and templates — and
// they're zero-cost: generic code compiles to type-specific machine code.
//
//   - defining & implementing traits: required + default methods
//   - trait bounds: `T: Summary` — generics with requirements
//   - generic functions, generic structs, `where` clauses
//   - monomorphization: why generics cost nothing at runtime
//   - Display: writing your own `{}` formatting (Debug is for developers,
//     Display is for users)
//   - a real-world capstone: a Shape trait, generic functions, and
//     heterogeneous collections via trait objects (Box<dyn Shape>)
//
// You've been using traits all along: #[derive(...)] (Lesson 06)
// implements standard traits, closures implement the Fn traits
// (Lesson 08), `+` is the Add trait, and `for` loops run on
// IntoIterator (Lesson 09). This lesson makes it explicit.
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::fmt;

fn main() {
    traits_basics();
    generic_functions();
    generic_types();
    implementing_display();
    real_world_shapes();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// A TRAIT defines shared BEHAVIOR — a contract of methods a type can
/// implement. Think "interface" from other languages, but with default
/// implementations and no inheritance.
///
/// Real-world relatives: Iterator, Display, Clone, PartialEq — and every
/// #[derive(...)] from Lesson 06 was auto-implementing a trait.
trait Summary {
    /// REQUIRED method — every implementor must provide it.
    fn summarize(&self) -> String;

    /// DEFAULT method — comes for free; override only when needed.
    /// This is how traits evolve without breaking existing implementors.
    fn preview(&self) -> String {
        format!("PREVIEW: {}", self.summarize())
    }
}

struct Article {
    headline: String,
    author: String,
}

struct Tweet {
    username: String,
    content: String,
}

/// Implementing a trait = promising its methods exist for this type.
impl Summary for Article {
    fn summarize(&self) -> String {
        format!("\"{}\" by {}", self.headline, self.author)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }

    // Overriding a default trait method:
    fn preview(&self) -> String {
        format!("@{} posted a short update...", self.username)
    }
}

/// TRAITS AS BOUNDS — `T: Summary` reads "for any type T that implements
/// Summary." ONE function that works for every summarize-able type.
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize()); // required method
    println!("{}", item.preview()); // default method — free for every T
}

fn traits_basics() {
    println!("== Traits: shared behavior ==");

    let article = Article {
        headline: String::from("Rust 2024 is here"),
        author: String::from("alice"),
    };
    let tweet = Tweet {
        username: String::from("rustacean"),
        content: String::from("ownership changed my life"),
    };

    // Same function, two different types — both implement Summary:
    print_summary(&article);
    print_summary(&tweet);
    // exercise 1: build a Photo struct, implement Summary, call this:
    // print_summary(&photo);

    println!();
}

/// GENERIC FUNCTIONS — write once, use with any type.
///
/// The compiler MONOMORPHIZES: for each type you call it with, it emits
/// type-specific machine code. No runtime cost, no type-erasure tax —
/// this is the "zero-cost abstraction" you'll hear about everywhere.
///
/// (Assumes a non-empty slice — indexing panics otherwise, Lesson 09.)
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut biggest = &list[0];
    for item in list {
        if item > biggest {
            biggest = item;
        }
    }
    biggest
}

/// Safe alternative returning `Option<&T>` so empty slices never panic.
fn largest_safe<T: PartialOrd>(list: &[T]) -> Option<&T> {
    let (first, rest) = list.split_first()?;
    let mut biggest = first;
    for item in rest {
        if item > biggest {
            biggest = item;
        }
    }
    Some(biggest)
}

/// `where` clause — the same bounds, written below the signature. More
/// readable when bounds get complex; identical in meaning.
fn showtwice<T>(value: &T)
where
    T: Clone + fmt::Display,
{
    println!("  first:  {value}");
    let copied = value.clone(); // Clone: the bound makes .clone() legal
    println!("  second: {copied}");
}

fn generic_functions() {
    println!("== Generic functions ==");

    // Type inference picks T automatically — and the bound is checked
    // PER INSTANTIATION:
    println!("largest([3, 7, 2])       = {}", largest(&[3, 7, 2]));
    println!(
        "largest([\"pear\", \"fig\"]) = {}",
        largest(&["pear", "fig"])
    );
    println!("largest floats           = {}", largest(&[1.5, 9.2, 3.3]));
    // let bad = largest(&[vec![1, 2], vec![3]]); // Vec isn't PartialOrd -> compile error

    // where-clause version — same bounds as `T: Clone + Display`:
    showtwice(&5);
    showtwice(&String::from("hi"));

    println!();
}

/// GENERIC STRUCTS — the type is decided when you BUILD the value.
struct Pair<T> {
    x: T,
    y: T,
}

/// impl blocks are generic too — and note the split:
///   impl<T> Pair<T>          -> methods for ALL T
///   impl<T: Display> Pair<T> -> methods ONLY when T can be displayed
/// That's how a generic type gets capability-conditional methods.
impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Pair { x, y }
    }
}

impl<T: fmt::Display> Pair<T> {
    fn describe(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

fn generic_types() {
    println!("== Generic structs ==");

    let numbers = Pair::new(1, 2); // Pair<i32> — inferred
    let words = Pair {
        // struct literal syntax works too:
        x: String::from("rust"),
        y: String::from("fun"),
    }; // Pair<String>

    println!("numbers: {}", numbers.describe());
    println!("words:   {}", words.describe());

    // Bounds are real requirements, not decoration — closures are values
    // like any other, but they don't implement Display:
    // let f = |x: i32| x + 1;      // a closure (Lesson 08)
    // let fns = Pair::new(f, f);   // Pair<{closure}> — legal to BUILD
    // println!("{}", fns.describe()); // compile error: no Display for closures (exercise 4)

    println!();
}

/// DISPLAY vs DEBUG — the two faces of formatting:
///   {:?}  Debug    — for DEVELOPERS. Derive it, print structs as-is.
///   {}    Display  — for USERS. Write it by hand, format beautifully.
///
/// Implementing Display is one of the most common things you'll write in
/// real Rust: any type printed with `{}` needs it.
#[derive(Debug)]
struct Celsius(f64); // tuple struct — Lesson 06 callback

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.0) // write! formats INTO the formatter
    }
}

fn implementing_display() {
    println!("== Display: your own formatting ==");

    let boiling = Celsius(100.0);
    let room = Celsius(21.35);

    println!("user-facing: {boiling} and {room}"); // Display — our format
    println!("developer:   {boiling:?}"); // Debug — the derived one

    // Display works anywhere `{}` appears — loops, format!, collections:
    let temps = vec![Celsius(0.0), Celsius(37.5), Celsius(100.0)];
    print!("readings: ");
    for t in &temps {
        print!("{t} ");
    }
    println!("(one Display impl, usable everywhere)");
    // exercise 5: add to_fahrenheit() + a Fahrenheit type with its own Display

    println!();
}

/// REAL-WORLD CAPSTONE — a Shape trait: the pattern behind GUI frameworks,
/// plugin systems, game entities, and anything with "many kinds of things
/// that share behavior."
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    /// Default method: every shape gets a description for free, and any
    /// shape may override it. (Compare: Summary::preview earlier.)
    fn describe(&self) -> String {
        format!("{} (area {:.2})", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }

    fn name(&self) -> String {
        String::from("circle")
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn name(&self) -> String {
        String::from("rectangle")
    }
}

/// GENERIC function — one concrete type per call site, decided at
/// COMPILE time and monomorphized (zero cost).
/// (`&impl Shape` as a parameter means the same thing — you'll see both.)
fn describe_generic<T: Shape>(s: &T) {
    println!("  [generic]   {}", s.describe());
}

fn real_world_shapes() {
    println!("== Real world: shapes ==");

    let circle = Circle { radius: 1.0 };
    let rectangle = Rectangle {
        width: 2.0,
        height: 3.0,
    };

    // Generic: each call site compiles its own copy for THAT type:
    describe_generic(&circle);
    describe_generic(&rectangle);

    // TRAIT OBJECT — a heterogeneous collection: circles and rectangles
    // side by side in ONE Vec. `dyn Shape` means "any type implementing
    // Shape, decided at RUNTIME" (Box puts it on the heap — smart
    // pointers get their own lesson later).
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 2.5 }),
        Box::new(Rectangle {
            width: 1.0,
            height: 4.0,
        }),
        Box::new(Circle { radius: 0.5 }),
    ];

    println!("collection (mixed types):");
    let mut total = 0.0;
    for shape in &shapes {
        println!("  {}", shape.describe()); // same call, different types
        total += shape.area();
    }
    println!("total area: {total:.2}");

    // Iterator toolkit callback (Lesson 09) — the same total in one line:
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("total area (iterator style): {total:.2}");
    // exercise 6: add a Triangle, override describe() for it, and push it
    // into `shapes` — the collection doesn't care how many types it holds

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_safe_handles_empty_and_non_empty() {
        let empty: [i32; 0] = [];
        assert_eq!(largest_safe(&empty), None);
        assert_eq!(largest_safe(&[4, 99, 12]), Some(&99));
    }

    #[test]
    fn default_method_override_works() {
        let tweet = Tweet {
            username: "rustacean".into(),
            content: "traits".into(),
        };
        assert_eq!(tweet.preview(), "@rustacean posted a short update...");
    }
}
