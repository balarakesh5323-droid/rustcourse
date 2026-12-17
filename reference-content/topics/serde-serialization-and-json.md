---
id: serde-serialization-and-json
title: Serde Serialization, Deserialization & JSON
shortDescription: "`Serialize` and `Deserialize` derives, field/enum attributes (`rename_all`, `flatten`, `tag`/`content`), dynamic `Value`, and strict parsing."
category: rust-backend-development
difficulty: intermediate
tags:
  - serde
  - serde_json
  - json
  - dto
  - attributes
aliases:
  - how do I deserialize JSON
  - Serde rename
  - enum tagging
prerequisites:
  - structs-and-methods
  - enums-and-pattern-matching
related:
  - axum-servers-routing-and-handlers
  - openapi-and-swagger-utoipa
projects:
  - 17_serde_and_serde_json
lastUpdated: "2026-12-17"
officialDocs:
  - title: Serde Official Documentation
    url: https://serde.rs/
  - title: serde_json Crate Docs
    url: https://docs.rs/serde_json/latest/serde_json/
---

## 1. What Is It?

**Quick Explanation:** `serde` is Rust's format-agnostic serialization framework (`Serialize` / `Deserialize`), paired with format crates like `serde_json`. Derive macros generate zero-boilerplate encoders/decoders controlled by `#[serde(...)]` attributes.

**Deep Dive:** Serde compiles directly to specialized visitor code for your structs and enums—no runtime reflection or hash-map lookups per field. It supports snake_case↔camelCase translation (`rename_all`), default fallbacks (`default`), flattening embedded structs (`flatten`), newtypes (`transparent`), strict validation (`deny_unknown_fields`), and four enum tagging layouts.

## 2. Why Does Rust Provide It?

Type-safe parsing catches missing fields, bad types (`"abc"` where `u32` is expected), and unknown keys at the API boundary before malformed data reaches business logic.

## 3. When Should I Use It?

- HTTP JSON request/response DTOs (`axum::Json<T>`), configuration files, JWT claims, Redis payloads, OpenAPI schemas.
- `serde_json::Value` / `json!` only when inspecting dynamic/untyped JSON trees (such as Lesson 23's `$ref` OpenAPI walker).

## 4. When Should I Avoid It?

- Avoid sharing a single struct with `#[serde(skip_serializing)]` for both input and output when input shouldn't require internal fields like `password_hash`—split `CreateUserRequest` (`Deserialize`) and `UserResponse` (`Serialize`).

## 5. Basic Syntax

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateItem {
    name: String,
    #[serde(default)]
    qty: u32,
}
```

## 6. Detailed Syntax

- **Four enum tagging representations:**
  1. Externally tagged (default): `{"Move": {"x": 1, "y": 2}}`
  2. Internally tagged (`#[serde(tag = "type")]`): `{"type": "Circle", "radius": 2.5}` (struct/unit variants only)
  3. Adjacently tagged (`#[serde(tag = "t", content = "c")]`): `{"t": "Tick", "c": 42}` (supports tuple variants)
  4. Untagged (`#[serde(untagged)]`): tries each variant in order
- **`#[serde(transparent)]`:** Serializes a newtype `struct UserId(u32)` as bare `42`.

## 7. Practical Examples

### [Repository Excerpt] `ApiUser` Attribute Translation (`lessons/17_serde_and_serde_json/src/main.rs#L146-L160`)

```rust
#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ApiUser {
    first_name: String,
    #[serde(rename = "eMail")]
    email: String,
    #[serde(default)]
    visit_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    #[serde(skip_serializing)]
    password_hash: String,
    #[serde(skip)]
    cached: bool,
}
```

## 8. Line-by-Line Explanation

1. `#[serde(rename_all = "camelCase")]` — Maps Rust `snake_case` fields to JS/REST `camelCase`.
2. `#[serde(skip_serializing_if = "Option::is_none")]` — Omits `"note": null` when `None`.
3. `#[serde(skip_serializing)]` — Prevents `password_hash` from leaving the process in JSON responses (though deserialization still requires it unless `default` is added or DTOs are split).

## 9. Common Mistakes

- **Overloading one struct for input & output:** `#[serde(skip_serializing)]` on `password_hash` still demands `"passwordHash"` in incoming JSON! Split request and response DTOs.
- **Internal tagging with tuple variants:** `#[serde(tag = "type")] enum Event { Tick(u64) }` fails to compile; use adjacent tagging (`tag = "t", content = "c"`).
- **Comparing JSON via `Debug` strings (`17_serde_and_serde_json/src/main.rs:497`):** Derive `PartialEq` instead of comparing `format!("{a:?}") == format!("{b:?}")`.

## 10. Compiler Errors and Solutions

- **`E0277: the trait Deserialize is not implemented`**: Add `#[derive(Deserialize)]` or enable `features = ["serde"]` on dependency crates like `chrono` or `uuid`.
- **`missing field` at runtime**: Check `rename_all` casing or add `#[serde(default)]` for optional fields.

## 11. Best Practices

- Separate Request (`Deserialize`) and Response (`Serialize`) DTOs cleanly.
- Use `#[serde(deny_unknown_fields)]` on strict configuration files and security-sensitive payloads.
- Use `#[serde(flatten)]` sparingly (note it disables `deny_unknown_fields` on the outer struct).

## 12. Performance Considerations

- Zero-copy deserialization (`&'a str` / `Cow<'a, str>` in `Deserialize<'de>`) avoids `String` allocations when input contains no JSON escapes.
- Use `serde_json::to_writer` / `from_reader` for large streaming payloads instead of intermediate `String`s.

## 13. Security Considerations

- Never serialize secrets (`password_hash`, signing keys, raw tokens); split public DTO structs (`UserOut`, Lesson 22) so SQL/domain structs with hashes aren't accidentally serialized.
- Bound JSON payload sizes (Axum's `DefaultBodyLimit`) to prevent memory exhaustion.

## 14. Production-Quality Usage

- **Beginner-friendly:** One `#[derive(Serialize, Deserialize)]` struct with `skip_serializing`.
- **Idiomatic:** Separate `NewPost` (`Deserialize`) and `Post` (`Serialize`) DTOs with `rename_all` and `skip_serializing_if`.
- **Production-ready:** Split DTOs + `deny_unknown_fields` on strict inputs + `PartialEq` round-trip tests + `utoipa::ToSchema` for OpenAPI sync.

## 15. Related Topics

- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)
- [OpenAPI & Swagger (utoipa)](/topics/openapi-and-swagger-utoipa)

## 16. Official Rust Documentation

- [Serde — Attributes](https://serde.rs/attributes.html)
- [Serde — Enum Representations](https://serde.rs/enum-representations.html)
