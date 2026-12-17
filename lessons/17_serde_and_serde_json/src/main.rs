// ============================================================================
// Lesson 17 — Serde and serde_json: Every Use Case
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p serde_and_serde_json
//
// Lesson 16's server spoke JSON in every handler — `Json<T>` extractors
// in, `Json<T>` replies out. Behind every one of those was serde. This
// lesson takes the costume off:
//
//   serde      — ONE data model, MANY formats (json, toml, yaml, bincode)
//   serde_json — the JSON format: to_string / from_str / Value / json!
//   #[derive]  — the machinery: annotations on YOUR types, no boilerplate
//
// The tour: round trips -> the attribute family -> enums in JSON (four
// tagging schemes) -> dynamic Value traversal -> error anatomy -> the
// config-file capstone. No network, no files, no runtime — serialization
// is synchronous CPU work, and everything here is deterministic data
// going out and coming back.
// ============================================================================

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

fn main() {
    why_serde();
    round_trip();
    shapes();
    enums_in_json();
    dynamic_json();
    errors_and_strictness();
    capstone_config();

    println!("Bytes out, types in, types back to bytes — that's the whole game.");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// WHY SERDE — data in RAM dies with the process. Everything outside is
/// bytes: config files, HTTP bodies, log lines, database rows, queue
/// messages. Serialization translates RAM <-> bytes; deserialization
/// translates back.
///
/// serde is a FRAMEWORK, not a format: one self-describing data model,
/// pluggable encodings (serde_json, toml, yaml, bincode, ...). Every
/// `#[serde(...)]` attribute in this lesson lives in serde and works
/// with ALL of them. serde_json is just the JSON one — the most used.
///
/// Callback: Lesson 16's `Json<T>` extractor and `Json<T>` reply WERE
/// serde — this lesson is that machinery, unpacked.
fn why_serde() {
    println!("== Why serde ==");

    println!("  RAM  -> bytes    serialize    (save, send, log)");
    println!("  bytes -> RAM     deserialize  (load, receive, parse)");
    println!();
    println!("serde = one data model, many formats. This lesson: serde_json.");
    println!("The #[serde(...)] attributes are format-agnostic — the same");
    println!("structs feed JSON today and TOML configs tomorrow.");
    println!();
    println!("You've met serde already: Lesson 16's Json<T> WAS serde,");
    println!("wearing a server costume (Lessons 06/07: structs + enums).");

    println!();
}

/// ROUND TRIP — the 90% case, start to finish: derive on a struct,
/// `to_string` out, `from_str` back. Field names match by default
/// (snake_case in Rust, snake_case in JSON — no ceremony).
///
/// `from_str` is generic over the TARGET type: the turbofish (or the
/// `let x: T = ...` annotation) is what tells serde what to build.
/// (`from_slice` / `from_reader` are the same thing over bytes and
/// files; strings keep this lesson deterministic.)
fn round_trip() {
    println!("== Round trip: derive, to_string, from_str ==");

    #[derive(Serialize, Deserialize, Debug)]
    struct User {
        name: String,
        age: u32,
    }

    let ada = User {
        name: String::from("ada"),
        age: 36,
    };

    // RAM -> bytes:
    let text = serde_json::to_string(&ada).unwrap();
    println!("  to_string(&ada)       -> {text}");

    // bytes -> RAM:
    let back: User = serde_json::from_str(&text).unwrap();
    println!("  from_str::<User>(..)  -> {back:?}");

    // Pretty is the SAME data for humans — indentation and newlines:
    println!("  to_string_pretty(&ada) ->");
    for line in serde_json::to_string_pretty(&ada).unwrap().lines() {
        println!("    {line}");
    }

    // The same JSON, parsed WITHOUT a struct — a dynamic view:
    let guessed: Value = serde_json::from_str(&text).unwrap();
    println!(
        "  from_str::<Value>(..) -> dynamic: name={}, age={}",
        guessed["name"], guessed["age"]
    );

    // A nested type WITHOUT #[derive(Deserialize)] — uncomment and read
    // the trait bound fire (exercise 1):
    //
    // struct Inner { label: String } // no derive!
    // #[derive(Deserialize)]
    // struct Outer { inner: Inner }
    // let parsed: Outer =
    //     serde_json::from_str(r#"{"inner": {"label": "x"}}"#).unwrap();
    // -> error[E0277]: the trait bound `Inner: serde::Deserialize<'de>`
    //    is not satisfied (fires on the field in `Outer` and on the
    //    derive itself — serde needs the derive on EVERY type in the tree)

    println!();
}

/// SHAPES — the attribute tour. JSON and your structs rarely agree out
/// of the box; `#[serde(...)]` is the translator, and these are the
/// eight annotations that cover most real disagreements:
///
///   rename_all          — every field: snake_case <-> camelCase, ...
///   rename              — one field, one-off
///   skip                — never in, never out
///   skip_serializing    — out only (secrets stay home)
///   skip_deserializing  — in only (server-assigned values)
///   skip_serializing_if — out only, conditionally (hide empty Options)
///   default             — missing field -> the type's Default
///   default = "fn"      — missing field -> YOUR fallback
///
/// Plus two compositors: `flatten` (splice another struct's fields in
/// at this level) and `transparent` (newtype: serialize as the inner
/// value, no wrapper).
fn shapes() {
    println!("== Shapes: the #[serde(...)] attribute tour ==");

    #[derive(Serialize, Deserialize, Debug)]
    #[serde(rename_all = "camelCase")]
    struct ApiUser {
        first_name: String, // -> "firstName": JS interop, camelCase out
        #[serde(rename = "eMail")]
        email: String, // one-off override (yes, real APIs do exactly this)
        #[serde(default)] // missing in input -> 0
        visit_count: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>, // None -> the key just isn't there
        #[serde(skip_serializing)]
        password_hash: String, // never leaves the process
        #[serde(skip)] // neither direction; filled in after parsing
        cached: bool,
    }

    let user = ApiUser {
        first_name: String::from("ada"),
        email: String::from("ada@example.com"),
        visit_count: 7,
        note: None,
        password_hash: String::from("$2b$12$never-shows"),
        cached: true,
    };

    // OUT: camelCase keys, no password_hash, no cached, no note:
    println!(
        "  serialize    -> {}",
        serde_json::to_string(&user).unwrap()
    );

    // IN: visitCount missing -> default (0); note missing -> None;
    // unexpected fields are IGNORED by default (lenient — see exercise 5):
    let minimal = r#"{"firstName": "grace", "eMail": "grace@example.com",
                      "passwordHash": "x", "unexpectedField": 42}"#;
    let parsed: ApiUser = serde_json::from_str(minimal).unwrap();
    println!("  deserialize  -> {parsed:?}");
    println!(
        "                 ^ visitCount -> {} (default), cached -> {} (skip), extras ignored",
        parsed.visit_count, parsed.cached
    );
    // skip_serializing blocks the way OUT only — the hash still comes
    // IN (it's required on input unless it has a default):
    println!(
        "                 ^ password_hash is in RAM: {:?}",
        parsed.password_hash
    );

    // flatten — one struct's fields spliced into another's JSON:
    #[derive(Serialize, Deserialize, Debug)]
    struct Meta {
        version: u32,
        env: String,
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct Doc {
        title: String,
        #[serde(flatten)]
        meta: Meta,
    }

    let doc = Doc {
        title: String::from("notes"),
        meta: Meta {
            version: 2,
            env: String::from("dev"),
        },
    };
    println!(
        "  flatten      -> {}  (no \"meta\" wrapper)",
        serde_json::to_string(&doc).unwrap()
    );

    // transparent — a newtype that serializes as its INNER value:
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(transparent)]
    struct UserId(u32);

    println!(
        "  transparent  -> {}  (not a wrapper object)",
        serde_json::to_string(&UserId(42)).unwrap()
    );

    println!();
}

/// ENUMS IN JSON — JSON has no enum (Lesson 07's sums have no JSON
/// counterpart), so serde has to invent the shape. Four tagging schemes,
/// all chosen with one attribute:
///
///   (default)    externally tagged — "Quit" / {"Echo":"hi"} / {"Move":{...}}
///   tag = "type" internally tagged — {"type":"Circle","radius":1.5}
///   tag + content adjacently tagged — {"t":"Tick","c":7}
///   untagged     no tag at all — deserialize tries variants IN ORDER
///
/// Which one? Whatever the consumer expects. Internally tagged (one
/// "type" discriminator key, fields inline) is the most common in REST
/// APIs. Variant casing usually wants `rename_all = "snake_case"`.
fn enums_in_json() {
    println!("== Enums in JSON: four tagging schemes ==");

    // 1. Default (externally tagged): unit variants are bare strings;
    //    newtype and struct variants get wrapped in {"Variant": ...}:
    #[derive(Serialize, Deserialize, Debug)]
    enum Message {
        Quit,
        Echo(String),
        Move { x: i32, y: i32 },
    }

    for msg in [
        Message::Quit,
        Message::Echo(String::from("hi")),
        Message::Move { x: 1, y: 2 },
    ] {
        println!("  external     -> {}", serde_json::to_string(&msg).unwrap());
    }

    // 2. Internally tagged — a "type" key discriminates, fields inline:
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(tag = "type")]
    enum Shape {
        Circle { radius: f64 },
        Rect { width: f64, height: f64 },
    }

    println!(
        "  internal     -> {}",
        serde_json::to_string(&Shape::Circle { radius: 1.5 }).unwrap()
    );
    // The tag is what from_str reads to PICK the variant:
    let back: Shape = serde_json::from_str(r#"{"type": "Circle", "radius": 2.0}"#).unwrap();
    println!("  internal in  -> {back:?}");

    // 3. Adjacently tagged — tag and content as siblings:
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(tag = "t", content = "c")]
    enum Event {
        Tick(u64),
        Data(String),
    }

    println!(
        "  adjacent     -> {}  and  {}",
        serde_json::to_string(&Event::Tick(7)).unwrap(),
        serde_json::to_string(&Event::Data(String::from("x"))).unwrap()
    );

    // 4. Untagged — no marker; serialize as the inner value, deserialize
    //    by TRYING each variant in order:
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(untagged)]
    enum Payload {
        Number(u32),
        Text(String),
    }

    println!(
        "  untagged     -> {}  and  {}",
        serde_json::to_string(&Payload::Number(42)).unwrap(),
        serde_json::to_string(&Payload::Text(String::from("hi"))).unwrap()
    );
    let n: Payload = serde_json::from_str("42").unwrap();
    let t: Payload = serde_json::from_str("\"hi\"").unwrap();
    println!("  untagged in  -> {n:?} and {t:?} (Number tried first)");

    println!();
}

/// DYNAMIC JSON — when the shape ISN'T yours: webhooks, third-party
/// APIs, log lines. `Value` is serde's enum of every JSON value;
/// `json!` builds them inline. The traversal rules that prevent the
/// classic "index out of bounds" panic:
///
///   v["key"]      — NEVER panics; a missing key reads as Value::Null
///   v.get("key")  — Option<&Value>, for "is the key even there?"
///   .as_str() / .as_i64() / .as_f64() / .as_bool()
///                  — Option, for "what type is it, really?"
///   .is_null()    — for "did it come back empty?"
///
/// Rule of thumb: KNOWN shape -> derive a struct; UNKNOWN shape ->
/// Value. Most real code uses both.
fn dynamic_json() {
    println!("== Dynamic JSON: Value and json! ==");

    // Build without a struct (the macro — takes Rust literals):
    let webhook = json!({
        "event": "push",
        "repo": { "name": "rustdemo", "stars": 7 },
        "commits": ["a1b2c3", "d4e5f6"],
    });

    // Traverse — every step yields Option or Null, never panics:
    let event = webhook["event"].as_str().unwrap_or("?");
    let stars = webhook["repo"]["stars"].as_i64().unwrap_or(0);
    let first_commit = webhook["commits"][0].as_str().unwrap_or("?");
    println!("  event={event}  stars={stars}  first_commit={first_commit}");

    // Missing data is Null, not a crash:
    println!(
        "  webhook[\"author\"] -> {}  (is_null: {})",
        webhook["author"],
        webhook["author"].is_null()
    );

    // get() distinguishes "missing" from "present but null":
    println!(
        "  .get(\"nope\")  -> {:?}   .get(\"event\") -> {:?}",
        webhook.get("nope"),
        webhook.get("event")
    );

    // Arrays: as_array() gives Option<&Vec<Value>>:
    if let Some(commits) = webhook["commits"].as_array() {
        println!("  commits        -> {} entries", commits.len());
    }

    // The bridge between worlds — to_value / from_value:
    #[derive(Serialize, Deserialize, Debug)]
    struct Point {
        x: i32,
        y: i32,
    }

    let v = serde_json::to_value(&Point { x: 1, y: 2 }).unwrap();
    let back: Point = serde_json::from_value(v.clone()).unwrap();
    println!("  to_value       -> {v}   from_value -> {back:?}");

    println!();
}

/// ERRORS & STRICTNESS — serde_json is picky, and that's the point.
/// Every parse returns a Result; the error says WHERE (line/column)
/// and WHAT (expected vs got). The three errors you'll actually hit:
///
///   syntax  — malformed JSON, with a position you can show the user
///   type    — the JSON value doesn't fit the field (`2.5` is not a u32)
///   unknown — a field the struct doesn't have (only with deny_unknown_fields)
///
/// The pattern: HANDLE the Result (below, errors are printed). The
/// anti-pattern: `.unwrap()` on untrusted input — the probes at the
/// bottom of this section are that mistake, live.
fn errors_and_strictness() {
    println!("== Errors and strictness ==");

    #[derive(Serialize, Deserialize, Debug)]
    struct Level {
        level: u32,
    }

    // 1. Syntax — position included, so you can point at the mistake:
    let err = serde_json::from_str::<Level>("{oops}").unwrap_err();
    println!("  syntax   -> {err}");

    // 2. Type — JSON has ONE number type; it is not automatically
    //    "your" number type. Fractions don't fit integers, by design:
    let err = serde_json::from_str::<Level>(r#"{"level": 2.5}"#).unwrap_err();
    println!("  type     -> {err}");

    // ...and strings aren't integers either (by default):
    let err = serde_json::from_str::<Level>(r#"{"level": "42"}"#).unwrap_err();
    println!("  type     -> {err}");

    // 3. Unknown fields — IGNORED by default (lenient). With
    // deny_unknown_fields, a typo in a config becomes an ERROR:
    #[derive(Serialize, Deserialize, Debug)]
    #[serde(deny_unknown_fields)]
    struct Strict {
        name: String,
    }

    let err = serde_json::from_str::<Strict>(r#"{"name": "ok", "nmae": "typo"}"#).unwrap_err();
    println!("  unknown  -> {err}");

    // The probes: the SAME errors, via the `.unwrap()` habit on
    // untrusted input. Uncomment ONE at a time, run, and watch the
    // error you just read become a panic (exercises 2-4):
    //
    // let bad: Level = serde_json::from_str("{oops}").unwrap();
    // let bad: Level = serde_json::from_str(r#"{"level": 2.5}"#).unwrap();
    // let bad: Strict =
    //     serde_json::from_str(r#"{"name": "x", "typo": 1}"#).unwrap();
    // -> panic (in order): called `Result::unwrap()` on an `Err` value:
    //    Error("key must be a string", line: 1, column: 2)
    //    Error("invalid type: floating point `2.5`, expected u32", ...)
    //    Error("unknown field `typo`, expected `name`", ...)
    //    ...and main dies — that's the unwrap habit, live

    println!();
}

/// CAPSTONE — the config-file pattern, THE most common real-world
/// serde use: a struct tree mirroring a config file on disk, with
/// defaults so old configs keep working as the program grows.
///
/// The raw string below is what the "file" contains — note what's
/// MISSING (logLevel, features) and watch what that triggers. This is
/// exactly how CLI tools (and Lesson 16's server, with a tweak) load
/// their settings.
fn capstone_config() {
    println!("== Capstone: the config-file pattern ==");
    println!();

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct AppConfig {
        name: String,
        server: ServerConfig,
        #[serde(default = "default_log_level")] // missing -> YOUR fallback
        log_level: String,
        #[serde(default)] // missing -> Features::default() (all false)
        features: Features,
    }

    #[derive(Debug, Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ServerConfig {
        host: String,
        port: u16,
    }

    #[derive(Debug, Serialize, Deserialize, Default)]
    #[serde(rename_all = "camelCase")]
    struct Features {
        dark_mode: bool,
        telemetry: bool,
    }

    fn default_log_level() -> String {
        String::from("info")
    }

    // The "file on disk" — missing logLevel and features ON PURPOSE:
    let file = r#"{"name": "rustdemo", "server": {"host": "127.0.0.1", "port": 8080}}"#;
    println!("  config.json -> {file}");

    let config: AppConfig = serde_json::from_str(file).unwrap();
    println!("  parsed      -> {config:?}");
    println!("                ^ defaults filled in: logLevel \"info\", features off");

    // Pretty-print — what you'd write BACK to disk for a human:
    println!();
    println!("  to_string_pretty:");
    for line in serde_json::to_string_pretty(&config).unwrap().lines() {
        println!("    {line}");
    }

    // Round trip: parse the pretty output again — identical:
    let reparsed: AppConfig =
        serde_json::from_str(&serde_json::to_string_pretty(&config).unwrap()).unwrap();
    assert_eq!(format!("{config:?}"), format!("{reparsed:?}"));
    println!();
    println!("  round trip identical — save/load is symmetric");

    println!();
    println!("Same structs + the `toml` crate = TOML configs. Same structs +");
    println!("Lesson 16's Json<T> = an API. The attributes never change.");

    println!();
}
