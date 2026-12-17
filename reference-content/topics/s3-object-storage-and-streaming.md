---
id: s3-object-storage-and-streaming
title: S3 Object Storage, Streaming & Presigned URLs
shortDescription: "`aws-sdk-s3` client config, Axum `Multipart`, streaming `ByteStream` downloads with `try_unfold`, multipart S3 uploads, and presigned URLs."
category: rust-backend-development
difficulty: advanced
tags:
  - s3
  - aws-sdk-s3
  - streaming
  - multipart
  - presigned
  - ByteStream
aliases:
  - S3 object storage
  - presigned URLs
  - Body::from_stream
prerequisites:
  - axum-servers-routing-and-handlers
  - async-concurrency-and-arc-mutex
related:
  - axum-middleware-and-extractors
projects:
  - 20_s3_object_storage
lastUpdated: "2026-12-17"
officialDocs:
  - title: aws-sdk-s3 Crate Docs
    url: https://docs.rs/aws-sdk-s3/latest/aws_sdk_s3/
  - title: Axum Body::from_stream
    url: https://docs.rs/axum/latest/axum/body/struct.Body.html#method.from_stream
---

## 1. What Is It?

**Quick Explanation:** Object storage (`aws-sdk-s3`) stores immutable blobs under flat string keys inside buckets. In Axum, you stream S3 downloads without buffering full objects in RAM via `futures::stream::try_unfold` + `Body::from_stream`, delegate direct client transfers via presigned URLs, and classify SDK failures via `err.as_service_error()`.

**Deep Dive:** S3 has no real folders—prefixes (`uploads/`) and delimiters (`/`) emulate hierarchy (`CommonPrefixes`). For local S3-compatible stores (RustFS, MinIO), `force_path_style(true)` avoids DNS subdomain bucket routing. Large files benefit from S3 multipart uploads (`create_multipart_upload` → `upload_part` → `complete_multipart_upload`) or presigned URLs so binary traffic bypasses the API server altogether.

## 2. Why Does Rust Provide It?

Streaming `ByteStream` chunks directly through Axum's `Body::from_stream` keeps server memory constant (O(chunk_size)) even when serving gigabyte files concurrently.

## 3. When Should I Use It?

- User uploads, media assets, PDFs, backups, exports.
- **Streaming download (`Body::from_stream`):** When your API must authorize and proxy private S3 objects.
- **Presigned URLs (`PresigningConfig`):** When clients can upload/download directly to S3 with short-lived signed links.

## 4. When Should I Avoid It?

- Avoid buffering multi-megabyte uploads with `field.bytes().await` in production—stream multipart chunks or issue presigned PUT URLs.
- Avoid storing high-churn relational metadata in S3 tags—store metadata in PostgreSQL and the blob key in S3.

## 5. Basic Syntax

```rust
let request = state
    .client
    .get_object()
    .bucket(&state.bucket)
    .key(key)
    .customize()
    .presigned(PresigningConfig::expires_in(Duration::from_secs(60))?)
    .await?;
```

## 6. Detailed Syntax

- **Wildcard key routes in Axum 0.8:** `/files/{*key}` captures nested paths like `uploads/2026/report.pdf` (trim leading `/` with `key.trim_start_matches('/')`).
- **Service error matching:**
  ```rust
  match err.as_service_error() {
      Some(GetObjectError::NoSuchKey(_)) => ApiError::NotFound("no object with that key".into()),
      _ => ApiError::S3(err.to_string()),
  }
  ```

## 7. Practical Examples

### [Repository Excerpt] Streaming Download & Service Error Classification (`lessons/20_s3_object_storage/src/main.rs#L984-L1027`)

```rust
let body = Body::from_stream(futures::stream::try_unfold(
    out.body,
    |mut stream| async move {
        match stream.try_next().await {
            Ok(Some(chunk)) => Ok(Some((chunk, stream))),
            Ok(None) => Ok(None),
            Err(err) => Err(err),
        }
    },
));

fn classify_get_error(err: SdkError<GetObjectError>) -> ApiError {
    match err.as_service_error() {
        Some(GetObjectError::NoSuchKey(_)) => ApiError::NotFound("no object with that key".into()),
        _ => ApiError::S3(err.to_string()),
    }
}
```

## 8. Line-by-Line Explanation

1. `futures::stream::try_unfold(out.body, ...)` — Pulls one `Bytes` chunk per HTTP body poll from S3's `ByteStream` without loading the entire object into memory.
2. `err.as_service_error()` — Distinguishes S3 `NoSuchKey` (HTTP 404) from network/TLS/auth errors (HTTP 500) without string-matching error messages.

## 9. Common Mistakes

- **Path traversal / key overwrite (`20_s3_object_storage/src/main.rs:903-917`):** Interpolating unsanitized `field.file_name()` into `format!("uploads/{file_name}")` allows `../` sequences or silently overwrites existing files. Generate server-side UUID keys and store the original filename as metadata or in PostgreSQL!
- **Panicking on S3 metadata headers (`src/main.rs:1001-1012`):** Calling `HeaderValue::from_str(...).expect(...)` on returned object `content_type` or `etag` can panic if metadata contains unexpected bytes; convert fallibly with `.ok()`.
- **Truncated listings (`src/main.rs:930-953`):** Calling `list_objects_v2` once without `continuation_token` misses keys beyond 1,000 objects.
- **Unaborted failed multipart uploads:** Always call `abort_multipart_upload` on error paths so orphaned S3 parts don't accumulate storage charges.

## 10. Compiler Errors and Solutions

- **`E0277: Stream item is not Bytes`**: Check `aws-smithy-types` + `futures::stream::try_unfold` error types implement `Into<axum::BoxError>`.
- **`Multipart` feature missing**: Enable `axum = { version = "0.8", features = ["multipart"] }`.

## 11. Best Practices

- Generate opaque UUID keys (`uploads/{tenant_id}/{uuid}`) rather than trusting client filenames.
- Always stream downloads (`Body::from_stream`) and abort failed multipart uploads.
- Use IAM role / default credential chain in AWS production instead of static keys + `force_path_style(true)`.

## 12. Performance Considerations

- Streaming via `try_unfold` keeps memory flat under concurrent downloads.
- Presigned URLs offload bandwidth completely from Axum to S3/CDN.

## 13. Security Considerations

- Sanitize or replace `field.file_name()`, enforce content-type/size limits, and set `Content-Disposition: attachment` when serving untrusted user uploads to prevent stored XSS.
- Keep presigned URL expirations short (seconds to a few minutes) and log internal `SdkError` details server-side rather than returning `err.to_string()`.

## 14. Production-Quality Usage

- **Beginner-friendly:** `put_object` from `field.bytes().await` using `field.file_name()` directly.
- **Idiomatic:** `try_unfold` streaming downloads + `as_service_error()` 404 classification + presigned URLs.
- **Production-ready:** Server-generated UUID keys, safe `HeaderValue::from_str(...).ok()`, `continuation_token` pagination, multipart abort cleanup, and sanitized `ApiError` 500s.

## 15. Related Topics

- [Axum Servers, Routing & Handlers](/topics/axum-servers-routing-and-handlers)
- [Multi-Tenancy Architecture](/topics/multi-tenancy-architecture)

## 16. Official Rust Documentation

- [AWS SDK for Rust — `aws-sdk-s3`](https://docs.rs/aws-sdk-s3/latest/aws_sdk_s3/)
- [Axum `Multipart` Extractor](https://docs.rs/axum/latest/axum/extract/struct.Multipart.html)
