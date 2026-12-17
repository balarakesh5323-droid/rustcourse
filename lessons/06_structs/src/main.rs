// ============================================================================
// Lesson 06 — Structs
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p structs
//
// A struct bundles related values under one name. This lesson covers:
//
//   - defining & creating structs (literals, shorthand, `..` update syntax)
//   - tuple structs and unit structs (the lightweight variants)
//   - methods in `impl` blocks: `&self` (read), `&mut self` (change),
//     `self` (consume) — ownership rules from Lesson 05 apply fully here
//   - `#[derive(...)]` for free Debug / Clone / PartialEq behavior
//   - structs in collections (Vec), the shape of most real programs
//   - a real-world example: a bank account that stores money in cents
//
// Each function below covers one concept. Read the comments, run the program,
// then try the exercises in README.md.
// ============================================================================

fn main() {
    defining_and_creating();
    tuple_and_unit_structs();
    methods_with_self();
    deriving_traits();
    structs_in_collections();
    real_world_account();

    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// The `User` from Lesson 05 — now with full explanation.
///
/// A struct DEFINITION names the fields and their types. Each field can be
/// a different type. The definition itself creates a new TYPE (`User`),
/// not a value.
struct User {
    username: String,
    email: String,
    active: bool,
    login_count: u32,
}

/// Struct literals create VALUES: every field must be provided.
///
/// Two shortcuts you'll see in real code:
///   - FIELD INIT SHORTHAND: `email` means `email: email` when a variable
///     has the same name as the field.
///   - `..` UPDATE SYNTAX: `User { email, ..user }` fills the remaining
///     fields from `user`. Careful: non-Copy fields (String!) are MOVED —
///     ownership rules from Lesson 05 still apply.
fn defining_and_creating() {
    println!("== Defining and creating structs ==");

    // A struct literal — all four fields required:
    let mut user = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        active: true,
        login_count: 0,
    };

    // Fields are accessed with dot notation; `mut` lets you change them:
    println!("{} <{}> active: {}", user.username, user.email, user.active);
    user.active = false;
    user.login_count += 1;
    println!(
        "after updates: active = {}, login_count = {}",
        user.active, user.login_count
    );

    // Shorthand + `..` update syntax build a NEW struct from an old one:
    let email = String::from("alice@newmail.com");
    let renamed = User {
        email,  // shorthand for `email: email`
        ..user  // remaining fields taken FROM user
    };
    // The String fields were MOVED out of `user` (bool/u32 are Copy, so
    // those were copied). Using `user` as a whole now is a compile error —
    // uncomment and read it (exercise 1):
    // println!("{}", user.username);

    println!("renamed: {} <{}>", renamed.username, renamed.email);
    println!();
}

/// TUPLE STRUCTS — struct names without field names. Lightweight "newtypes":
/// a distinct type wrapping an existing one, accessed with `.0`, `.1`, ...
///
/// The payoff: the compiler treats `Meters` and plain `f64` as DIFFERENT
/// types, so you can't accidentally mix them up.
struct Meters(f64);
struct Color(u8, u8, u8);

/// UNIT STRUCTS — a type with zero fields. Used as markers/type tags where
/// the type itself carries information, not data.
struct Ping;

fn tuple_and_unit_structs() {
    println!("== Tuple and unit structs ==");

    let width = Meters(12.5);
    println!(
        "width = {} m (field access with .0: {:.1})",
        width.0, width.0
    );

    let black = Color(0, 0, 0);
    let red = Color(255, 0, 0);
    println!(
        "black = ({}, {}, {}), red = ({}, {}, {})",
        black.0, black.1, black.2, red.0, red.1, red.2
    );

    // Type safety for free — Meters and f64 are different types:
    // let bad = width + 3.0; // compile error: no addition for Meters (exercise 4)
    // let fixed = Meters(width.0 + 3.0); // the intentional way

    // Unit struct: no data, just a type you can pass around as a tag.
    let ping = Ping;
    drop(ping); // nothing to free — unit structs are zero-sized
    println!("Ping — a unit struct: a type with zero fields (used as markers/tags)");
    println!();
}

/// METHODS live in `impl` ("implementation") blocks and take `self` as
/// their first parameter. Call them with dot syntax: `user.login()`.
///
/// The three flavors of `self` answer "what should this method do with
/// the data?":
///
///   &self    -> BORROW to read. The caller keeps ownership. (Most common.)
///   &mut self -> BORROW mutably: change the struct in place.
///   self     -> TAKE OWNERSHIP: consume the struct. Use when the method
///               finishes the value's life (close, into_*, finalize...).
///
/// Functions WITHOUT `self` are ASSOCIATED functions, called with `::`.
/// By convention `new()` is the constructor, returning `Self` (the type
/// itself). Note: constructors are `User::new(...)`, never `user.new(...)`.
impl User {
    /// Associated function (constructor): builds and returns a new User.
    fn new(username: &str, email: String) -> Self {
        User {
            username: username.to_string(), // &str -> owned String
            email,                          // shorthand: parameter already named `email`
            active: true,
            login_count: 0,
        }
    }

    /// &self — read-only borrow. Any number of these can run; the caller
    /// keeps ownership of the User.
    fn describe(&self) -> String {
        format!(
            "{} <{}> (active: {}, logins: {})",
            self.username, self.email, self.active, self.login_count
        )
    }

    /// &mut self — exactly ONE of these may run at a time (golden rule 1
    /// from Lesson 05), and it may change the struct.
    fn login(&mut self) {
        self.login_count += 1;
        if !self.active {
            self.active = true; // logging in reactivates the account
        }
    }

    /// self — CONSUMES the struct. After calling this, the User is gone;
    /// we take its fields apart to build a final record. This is the
    /// method flavor for "this value's job is done".
    fn into_record(self) -> String {
        format!(
            "ARCHIVED {} — {}, {} login(s)",
            self.username, self.email, self.login_count
        )
    }
}

fn methods_with_self() {
    println!("== Methods: &self, &mut self, self ==");

    // Constructor — associated function, so `::` syntax:
    let mut user = User::new("bob", String::from("bob@example.com"));

    // Method call sugar: `user.login()` is exactly `User::login(&mut user)`.
    user.login();
    user.login();
    println!("{}", user.describe()); // &self: read-only, user survives

    // Consuming method: takes OWNERSHIP of `user`.
    let record = user.into_record();
    println!("{record}");
    // println!("{}", user.describe()); // compile error: `user` was moved

    // Constructors + methods compose naturally:
    let mut carol = User::new("carol", String::from("carol@example.com"));
    carol.login();
    println!("{}", carol.describe());
    println!();
}

/// `#[derive(...)]` asks the compiler to auto-implement common traits
/// (trait = shared behavior; full lesson later) for your struct.
/// In real codebases you'll derive these almost everywhere:
///
///   Debug     -> printable with `{:?}`
///   Clone     -> explicit `.clone()` deep copy (Lesson 05!)
///   PartialEq -> `==` compares the struct field by field
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn deriving_traits() {
    println!("== Deriving traits ==");

    let a = Point { x: 1, y: 2 };

    // Debug -> {:?} debug formatting
    println!("Debug:     a = {a:?}");

    // Clone -> an independent deep copy
    let b = a.clone();
    println!("Clone:     b = {b:?} (a and b are independent)");

    // PartialEq -> == compares CONTENTS, field by field (not memory address)
    let same = Point { x: 1, y: 2 };
    let different = Point { x: 9, y: 2 };
    println!(
        "PartialEq: a == same -> {} , a == different -> {}",
        a == same,
        a == different
    );

    println!();
}

/// Structs in collections — the shape of most real programs.
///
/// The ownership rules from Lesson 05 apply exactly as before:
///   - `for user in &team`    -> borrow each element to READ
///   - `for user in &mut team` -> borrow each element to MUTATE
///   - searching returns a BORROW (&User), not a copy of the data
fn structs_in_collections() {
    println!("== Structs in collections ==");

    let mut team = vec![
        User::new("alice", String::from("alice@example.com")),
        User::new("bob", String::from("bob@example.com")),
        User::new("carol", String::from("carol@example.com")),
    ];

    // Borrow to read:
    println!("roster:");
    for user in &team {
        println!("  {}", user.describe());
    }

    // Borrow mutably to update every member in place:
    for user in &mut team {
        user.login();
    }
    println!("after everyone logged in:");
    for user in &team {
        println!("  {}", user.describe());
    }

    // Find one member — we get back a BORROW (&User), the Vec keeps owning:
    let mut found = None;
    for user in &team {
        if user.username == "bob" {
            // String == &str works (Lesson 04)
            found = Some(user);
            break;
        }
    }
    match found {
        Some(u) => println!("found {} (login_count = {})", u.username, u.login_count),
        None => println!("bob not found"),
    }

    println!();
}

/// REAL-WORLD EXAMPLE — a bank account.
///
/// Design choices you'd see in a real codebase:
///   - money is stored in INTEGER CENTS (Lesson 02: floats lie about money),
///   - the balance can only change through methods (`&mut self`) — the
///     struct definition + methods are the account's whole public face,
///   - `withdraw` VALIDATES and returns false on insufficient funds —
///     the caller decides what to do (no panic, no exception),
///   - `close(self)` CONSUMES the account: after closing, the compiler
///     makes "use after close" impossible. No runtime bugs, ever.
struct Account {
    owner: String,
    balance_cents: i64,
}

impl Account {
    fn new(owner: &str) -> Self {
        Account {
            owner: owner.to_string(),
            balance_cents: 0,
        }
    }

    fn deposit(&mut self, cents: i64) {
        self.balance_cents += cents;
    }

    /// Returns false when there aren't enough funds.
    fn withdraw(&mut self, cents: i64) -> bool {
        if cents > self.balance_cents {
            return false; // early return — Lesson 03
        }
        self.balance_cents -= cents;
        true
    }

    fn balance(&self) -> i64 {
        self.balance_cents
    }

    /// Consuming method: closing takes ownership. The account cannot be
    /// used afterwards — the compiler enforces it.
    fn close(self) -> String {
        format!(
            "Account of {} closed with {} cents remaining",
            self.owner, self.balance_cents
        )
    }
}

fn real_world_account() {
    println!("== Real world: bank account ==");

    let mut acct = Account::new("alice");

    acct.deposit(50_000); // $500.00, stored as cents
    println!("deposit  $500.00 -> balance: {} cents", acct.balance());

    let ok = acct.withdraw(70_000);
    println!(
        "withdraw $700.00 -> {}",
        if ok {
            "succeeded"
        } else {
            "REJECTED: insufficient funds"
        }
    );

    let ok = acct.withdraw(30_000);
    println!(
        "withdraw $300.00 -> {}",
        if ok {
            "succeeded"
        } else {
            "REJECTED: insufficient funds"
        }
    );
    println!("balance: {} cents", acct.balance());

    let receipt = acct.close();
    println!("{receipt}");
    // acct.deposit(1); // compile error: `acct` was moved into close()

    println!();
}
