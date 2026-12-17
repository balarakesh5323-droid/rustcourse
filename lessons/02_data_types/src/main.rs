// ============================================================================
// Lesson 02 — Data Types
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p data_types
//
// Rust's types split into two groups:
//
//   SCALAR   (a single value): integers, floats, bool, char
//   COMPOUND (several values): tuples, arrays  (+ strings as a special case)
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

use std::mem::size_of;

fn main() {
    integers();
    floating_point();
    booleans_and_chars();
    strings();
    tuples();
    arrays();
    type_aliases();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// INTEGER types — signed (`i`) and unsigned (`u`), in fixed widths.
///
/// Signed types can be negative; unsigned types cannot. The width (8, 16,
/// 32, 64, 128 bits) says how much memory the value takes and how big its
/// range is. `isize` / `usize` match the pointer width of the machine
/// (64-bit on almost everything today).
///
/// Defaults: `i32` for integers, `f64` for floats. Use a suffix like `42_u8`
/// or an annotation like `let x: u8 = ...` when you need something else.
fn integers() {
    println!("== Integers ==");

    let default_int = 42; // no suffix, no annotation -> i32 (the default)
    let small: u8 = 200; // unsigned: 0..=255 only
    let big: i64 = -9_000_000_000_i64; // suffix + `_` separators for readability
    let sum = default_int + 8; // i32 + i32 — types must match!

    println!("i32 default        = {default_int}");
    println!("u8 (unsigned)      = {small}");
    println!("i64 (annotated+suffix) = {big}");
    println!("sum                = {sum}\n");

    println!("Type            Size    Range");
    println!("----            ----    -----");
    println!(
        "i8              {} B   {} ..= {}",
        size_of::<i8>(),
        i8::MIN,
        i8::MAX
    );
    println!(
        "i32             {} B   {} ..= {}",
        size_of::<i32>(),
        i32::MIN,
        i32::MAX
    );
    println!("u8              {} B   0 ..= {}", size_of::<u8>(), u8::MAX);
    println!(
        "u32             {} B   0 ..= {}",
        size_of::<u32>(),
        u32::MAX
    );
    println!(
        "i64             {} B   {} ..= {}",
        size_of::<i64>(),
        i64::MIN,
        i64::MAX
    );
    println!(
        "usize           {} B   0 ..= {}",
        size_of::<usize>(),
        usize::MAX
    );

    // Integer overflow is a BUG, not something to silently wrap around.
    // In a debug build, overflow panics; in release it wraps. Use the
    // explicit `*_add` family when wrapping/overflow is expected.
    //
    // Uncomment the next line and run (exercise 1 in the README):
    // let overflow = 255_u8 + 1;

    let wrapped = 255_u8.wrapping_add(1); // explicit, intentional wrapping
    println!("255_u8.wrapping_add(1) = {wrapped} (wrapped back to 0)\n");
}

/// FLOATING-POINT types — real numbers with decimals: `f32` and `f64`.
///
/// `f64` is the default (and faster on most modern CPUs); `f32` is used when
/// memory/precision trade-offs matter (graphics, ML).
///
/// Beware: dividing two integers TRUNCATES. `7 / 2` is `3`, not `3.5`.
fn floating_point() {
    println!("== Floating point ==");

    let pi = 3.14159; // f64 by default
    let small: f32 = 1.57; // f32 when annotated

    let half = 7 / 2; // integer division -> 3 (fraction discarded!)
    let precise = 7.0 / 2.0; // float division  -> 3.5

    println!("pi (f64)   = {pi}");
    println!("small (f32) = {small}");
    println!("7 / 2      = {half}   <- integer division truncates");
    println!("7.0 / 2.0  = {precise}");

    // Floats have limited precision — they are NOT exact:
    let inaccurate = 0.1 + 0.2;
    println!("0.1 + 0.2  = {inaccurate:.20}  <- not exactly 0.3!");
    println!("compare floats carefully; for money use integers (cents) or a decimal crate\n");
}

/// `bool` — the type of logic: `true` or `false`. Nothing else compiles.
///
/// `char` — a single Unicode character written in SINGLE quotes. It is not
/// an ASCII byte: it is a full Unicode scalar value and always 4 bytes.
fn booleans_and_chars() {
    println!("== Booleans and chars ==");

    let is_rust_fun: bool = true;
    let has_error = 1 > 2; // expressions produce bools too
    println!("is_rust_fun = {is_rust_fun}, 1 > 2 = {has_error}");

    let letter = 'R'; // single quotes -> char
    let crab = '🦀'; // even an emoji is ONE char
    let newline = '\n'; // escape sequences work too
    let yen = '\u{a5}'; // ...as does any Unicode code point

    println!("letter = {letter}, crab = {crab}");
    println!(
        "emoji size = {} bytes (char is always 4 bytes)",
        size_of_val(&crab)
    );
    println!("escape sequences: {newline:?} and {yen:?}");

    // Double quotes make a STRING SLICE (&str), not a char — that's a type
    // error, see strings() for the difference:
    // let bad: char = "a"; // cannot convert &str to char
    println!();
}

/// STRINGS — not a primitive type, but you'll use them constantly.
///
/// Two flavours you must know:
///   - `String`  — owned, growable, stored on the heap.
///   - `&str`    — a string SLICE: a borrowed view into some text
///                 (string literals are `&'static str`).
fn strings() {
    println!("== Strings ==");

    let mut owned = String::from("hello"); // owned, on the heap, growable
    owned.push_str(", Rust!"); // String can grow

    let slice: &str = &owned; // borrowing a String as a &str
    let literal: &str = "literals are &str"; // &str, baked into the binary

    println!(
        "owned = {owned} ({} bytes, capacity {})",
        owned.len(),
        owned.capacity()
    );
    println!("slice = {slice}");
    println!("literal = {literal}");

    // Indexing a string with `s[0]` is NOT allowed — characters are variable
    // width in UTF-8. Iterate or slice by byte ranges instead:
    let first_char = owned.chars().next().unwrap();
    println!("first char of owned = {first_char}");
    println!();
}

/// TUPLES — a fixed-length group of values, possibly of DIFFERENT types.
///
/// - Access with `.0`, `.1`, ... or destructure with `let (a, b) = ...`.
/// - The empty tuple `()` is the "unit" type — what functions return when
///   they have nothing to return.
fn tuples() {
    println!("== Tuples ==");

    let point: (f64, f64) = (10.5, -3.25);
    let person = ("Alice", 30, true); // mixed types are fine

    println!("point.0 = {}, point.1 = {}", point.0, point.1);

    // Destructure to pull values out into named variables:
    let (name, age, is_coder) = person;
    println!("{name} is {age}, coder: {is_coder}");

    // Nested tuples + destructuring work too (`_` ignores values we don't need):
    let matrix = ((1, 2), (3, 4));
    let ((a, _b), (_c, d)) = matrix;
    println!("matrix diagonals: {a}, {d}");

    let nothing = (); // the unit type
    println!("unit value = {nothing:?}\n");
}

/// ARRAYS — a fixed-length group of values, ALL of the SAME type.
///
/// Type is `[T; N]` — note the length is part of the type. Unlike tuples,
/// arrays are homogeneous and are stored contiguously (fast iteration).
/// Out-of-bounds indexing PANICS — use `.get()` when the index may be bad.
fn arrays() {
    println!("== Arrays ==");

    let weekdays = ["Mon", "Tue", "Wed", "Thu", "Fri"]; // [&str; 5]
    let zeros = [0; 8]; // [i32; 8] — "eight zeros", repeat syntax [value; n]
    let grid = [[0; 3]; 2]; // 2 rows of 3 zeros -> [[i32; 3]; 2]

    println!("weekdays[0] = {}, length = {}", weekdays[0], weekdays.len());
    println!("zeros = {zeros:?}");
    println!("grid  = {grid:?}");

    // Summing an array of numbers:
    let nums = [1, 2, 3, 4, 5];
    let total: i32 = nums.iter().sum();
    println!("sum of {nums:?} = {total}");

    // Out-of-bounds indexing panics at runtime:
    // let boom = nums[10]; // exercise 3 in the README: uncomment and run

    // `.get()` is the safe alternative — it returns an Option instead:
    match nums.get(10) {
        Some(v) => println!("got {v}"),
        None => println!("nums.get(10) returned None — no panic"),
    }
    println!();
}

/// Type ALIASES give an existing type a friendlier name.
///
/// `type X = Y;` does NOT create a new type — X and Y are interchangeable.
/// Useful for documenting intent (units, domain names, long signatures).
fn type_aliases() {
    println!("== Type aliases ==");

    type Kilometres = i32;
    type Celsius = f64;

    let distance: Kilometres = 42; // really just an i32
    let temperature: Celsius = 21.5; // really just an f64

    println!("distance = {distance} km, temperature = {temperature} °C");

    // Note: aliases are NOT checked against each other — both are i32:
    let mixed: Kilometres = 100_i32; // fine, Kilometres IS i32
    println!("mixed alias usage = {mixed}\n");
}
