---
id: openapi-and-swagger-utoipa
title: OpenAPI 3.1 & Swagger UI with utoipa
shortDescription: Code-first OpenAPI specs from Rust structs and doc comments (`ToSchema`, `#[utoipa::path]`, `#[derive(OpenApi)]`), offline `SwaggerUi`, and drift verification.
category: rust-backend-development
difficulty: intermediate
tags:
  - openapi
  - swagger
  - utoipa
  - documentation
  - ToSchema
aliases:
  - Swagger UI
  - OpenAPI spec
  - utoipa
prerequisites:
  - serde-serialization-and-json
  - axum-servers-routing-and-handlers
related:
  - rbac-authorization
projects:
  - 23_openapi_swagger
lastUpdated: "2026-12-17"
officialDocs:
  - title: utoipa Crate Docs
    url: https://docs.rs/utoipa/latest/utoipa/
  - title: utoipa-swagger-ui Crate Docs
    url: https://docs.rs/utoipa-swagger-ui/latest/utoipa_swagger_ui/
---

## 1. What Is It?

**Quick Explanation:** `utoipa` generates an OpenAPI 3.1 specification directly from your Rust DTOs (`#[derive(ToSchema)]`), handler annotations (`#[utoipa::path(...)]`), and doc comments (`///`). `utoipa-swagger-ui` (with `features = ["axum", "vendored"]`) embeds an offline interactive Swagger UI straight into your Axum `Router`.

**Deep Dive:** Hand-maintained `openapi.yaml` files inevitably drift out of sync with code. `utoipa` makes Rust types the single source of truth—and adding lightweight test-time coherence checks (`check_no_drift` and `check_refs_resolve`, as in Lesson 23) catches missing paths or dangling `$ref` schemas before deployment.

## 2. Why Does Rust Provide It?

Compile-time proc macros turn Rust's type system and `///` docstrings into machine-readable API contracts, client SDK inputs, and interactive Swagger docs with zero external build tools.

## 3. When Should I Use It?

- Public/partner REST APIs, internal platform APIs, frontend TypeScript client generation (`openapi-typescript`).
- Offline/air-gapped environments via `utoipa-swagger-ui` `vendored` feature.

## 4. When Should I Avoid It?

- Avoid leaving stale undocumented routes or forgetting `#[utoipa::path]` updates when changing paths—back it with CI checks (or `utoipa-axum` `OpenApiRouter` to couple route registration and OpenAPI paths).

## 5. Basic Syntax

```rust
#[derive(Serialize, ToSchema)]
struct Article {
    /// Server-assigned id.
    id: i64,
    title: String,
}

#[utoipa::path(
    get,
    path = "/articles",
    responses((status = 200, description = "List articles", body = [Article]))
)]
async fn list_articles(...) -> Json<Vec<Article>> { ... }
```

## 6. Detailed Syntax

- **Root document:** `#[derive(OpenApi)] #[openapi(paths(...), components(schemas(...)))] struct ApiDoc;`.
- **Merge into Axum:** `.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))`.
- **Dynamic spec hooks:** Implement `utoipa::Modify` to inject security schemes (`BearerAuth`) or runtime servers.

## 7. Practical Examples

### [Repository Excerpt] `ApiDoc`, `SwaggerUi` & Drift/`$ref` Verification (`lessons/23_openapi_swagger/src/main.rs#L480-L518, L734-L740`)

```rust
fn check_no_drift(spec: &Value) {
    let paths = spec["paths"].as_object().expect("spec has a paths object");
    for (method, path) in ROUTES {
        let Some(item) = paths.get(path) else {
            panic!("SPEC DRIFT: {method} {path} missing from spec");
        };
        assert!(item.get(method.to_ascii_lowercase().as_str()).is_some());
    }
}

let app = Router::new()
    .route("/articles", get(list_articles).post(create_article))
    .route("/articles/{id}", get(get_article).delete(delete_article))
    .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
    .with_state(state);
```

## 8. Line-by-Line Explanation

1. `SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi())` — Registers both the JSON spec route and the vendored HTML/JS UI on the same Axum `Router`.
2. `check_no_drift` + `check_refs_resolve` — Walks the generated `serde_json::Value` to confirm every registered route exists in `paths` and every `$ref` points to a real schema in `components.schemas`.

## 9. Common Mistakes

- **One-way drift checks (`23_openapi_swagger/src/main.rs:480-491`):** Checking only `ROUTES -> spec` misses *stale* paths left in `ApiDoc` after deleting a route from `build_app`—check both directions or use `utoipa_axum::router::OpenApiRouter`.
- **Non-schema `$ref` assumptions (`src/main.rs:497-518`):** `check_refs_resolve` assumes every `$ref` points to `#/components/schemas/<Name>`; `#/components/parameters/...` would look dangling unless handled.
- **Unprotected Swagger UI in sensitive environments:** Guard `/swagger-ui` or disable it if internal admin endpoints shouldn't be advertised publicly.

## 10. Compiler Errors and Solutions

- **`the trait ToSchema is not implemented`**: Add `#[derive(ToSchema)]` to every nested request/response struct and enum referenced in `#[utoipa::path]`.
- **Duplicate path parameter mismatch**: Ensure `{id}` in `#[utoipa::path(path = "/articles/{id}")]` matches `params(("id" = i64, Path, ...))`.

## 11. Best Practices

- Document validation rules (`1..=100 chars`) in struct `///` doc comments so they flow straight into Swagger UI.
- Add automated `#[test]` assertions running `check_no_drift` and `check_refs_resolve` (plus security scheme tests via `utoipa::Modify`).

## 12. Performance Considerations

- Call `ApiDoc::openapi()` once (or rely on `SwaggerUi` serving it) rather than regenerating huge specs on every request if exporting dynamically.

## 13. Security Considerations

- Document `401`/`403` responses and `SecurityAddon` (`HttpAuthScheme::Bearer`) accurately via `utoipa::Modify`, and omit internal-only admin endpoints from public specs if required.

## 14. Production-Quality Usage

- **Beginner-friendly:** Hand-written `openapi.yaml`.
- **Idiomatic:** `#[derive(ToSchema)]` + `#[utoipa::path]` + vendored `SwaggerUi`.
- **Production-ready:** Bidirectional spec drift tests in `#[test]`, `utoipa::Modify` bearer security schemes, and OpenAPI schema export in CI for frontend SDK generation.

## 15. Related Topics

- [Serde Serialization & JSON](/topics/serde-serialization-and-json)
- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)

## 16. Official Rust Documentation

- [utoipa Docs](https://docs.rs/utoipa/latest/utoipa/)
- [OpenAPI 3.1 Specification](https://spec.openapis.org/oas/v3.1.0)
