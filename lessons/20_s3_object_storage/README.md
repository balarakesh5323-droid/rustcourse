# Lesson 20 — S3 object storage: files in a bucket

Lesson 19 gave the backend a database for ROWS. This lesson gives it a
bucket for BLOBS — user files, images, backups, anything that isn't a
row — through the S3 API, the lingua franca of object storage. The same
code runs against real AWS or any S3-compatible server; only the
endpoint and credentials change. Two modes, like Lessons 16/18/19: the
guided tour by default, or `--serve` for the same file API on
`http://127.0.0.1:3003` for real.

## Concepts covered

| Concept | Key idea |
|---|---|
| `Client` from hand | `Config::builder().behavior_version_latest().region(..).credentials_provider(..).endpoint_url(..).force_path_style(true)` + `Client::from_conf(..)` — every knob visible, no `aws-config` magic. `Credentials::new(..)` implements `ProvideCredentials` directly; `Region`/`Credentials` come from `aws_sdk_s3::config`. |
| `force_path_style` | Virtual-hosted style (`bucket.host/key`) needs DNS the bucket owns; path style (`host/bucket/key`) works against localhost S3 servers. Real AWS doesn't need it — delete the line and drop `endpoint_url` when you go to production. |
| Bucket bootstrap | `head_bucket` asks "does it exist?" (`HeadBucketError::NotFound` → `create_bucket`). The tour's slate reset (list + delete every key) is `TRUNCATE ... RESTART IDENTITY`'s object-storage twin (Lesson 19). |
| `put_object` / `head_object` | Bytes in (with content type + user metadata), metadata back. No UPDATE in S3: a put on an existing key REPLACES the whole object. Every output field is an `Option` — headers can be absent. |
| `get_object` + `ByteStream` | The body is a STREAM, not a `String`. `collect()` buffers it (fine for a greeting); `try_next()` walks it chunk by chunk; section 9 pipes it straight into an axum response body via `Body::from_stream`. |
| S3 is FLAT | No folders — keys and one list operation. `prefix` filters by string; `delimiter` rolls keys into `CommonPrefixes` (the "folders" illusion); `max_keys` + `continuation_token` page through the results. Keys come back lexically sorted. |
| `SdkError<E>` + error enums | `as_service_error()` hands back the operation's enum (`GetObjectError::NoSuchKey`, `ListObjectsV2Error::NoSuchBucket`, ...) without consuming; `into_service_error()` consumes when you're done with it. Connector failures aren't service errors — `as_service_error` keeps handlers panic-free. |
| Idempotent delete | `delete_object` answers OK whether or not the key existed: DELETE states the desired END STATE, not a change to count. Lesson 19's `rows_affected()` said 1 then 0; S3 says OK twice. |
| Multipart upload | `create_multipart_upload` → `upload_part` ×N (independent, parallel, resumable; every part but the last ≥ 5 MiB) → `complete_multipart_upload` with the etag list. The completed etag is `hash-of-part-etagss-N`, not one MD5. Orphans: `abort_multipart_upload`. |
| Presigned URLs | `.customize().presigned(PresigningConfig::expires_in(..))` signs a request FOR SOMEONE ELSE — the signature rides in the query string, the secret never leaves the server. Verified in the tour with hand-rolled HTTP over a `TcpStream`: a browser is just another raw HTTP client. Wrong secret → 403 `SignatureDoesNotMatch` (exercise 4). |
| Capstone | The Lesson 19 pattern, object-storage edition: axum with `State<AppState>` where `AppState` holds `Client` (S3's connection pool — `Clone`, cheap). Multipart upload in (`Multipart` extractor), streamed download out, JSON everywhere else, one `ApiError` shape. |

## Real-world notes

- **Why RustFS, not MinIO.** MinIO went source-only in October 2025
  and its community image is no longer freely pullable. RustFS
  (Apache-2.0, written in Rust) fills the hole: one `docker run`, the
  same S3 API. The lesson speaks *the S3 API*, so nothing here changes
  when you point it at real AWS.
- **Presigning is math, not a check.** `presigned()` never asks the
  server anything — it computes a signature over method + path + query
  + expiry. A presigned URL for a missing key "presigns fine" and 404s
  on use; a wrong secret presigns fine and 403s on use. The server
  rejects; the SDK can't.
- **Keys are strings, sort of.** S3 has no directories, no rename
  (move = copy + delete), and lists in lexical order. Model "folders"
  as key prefixes; paginate every list (`max_keys` caps a response);
  treat the continuation token as opaque — hand it back, never parse it.
- **Stream, don't buffer.** `collect()` is fine for 51 bytes, fatal for
  10 GiB. Section 9's `try_unfold` adapter keeps the whole object out
  of memory: chunks flow S3 → server → client without a full copy.
- **Deletes are cheap, listings aren't.** Idempotent DELETE makes
  retries and double-clicks safe. But `list_objects_v2` bills per 1000
  keys — cache listings or invert the design (store file metadata in
  your database, blobs in S3) for big buckets.
- **The multipart etag is not an MD5.** `"...-2"` means "two parts".
  Never use etags for content comparison across upload strategies.
- **Bucket-per-environment, prefix-per-feature** is the common layout;
  the capstone's `uploads/` prefix is the same idea.
- Beyond this lesson: bucket policies + lifecycle rules (expiry,
  versioning), server-side encryption, `copy_object`, and presigned
  POSTs with content-length policies for browser-direct uploads.

## Run it

First, an S3-compatible server. Quickest way (Docker):

```bash
docker run -d --name rustdemo-rustfs \
    -e RUSTFS_ACCESS_KEY=rustdemo -e RUSTFS_SECRET_KEY=rustdemo123 \
    -p 9000:9000 -p 9001:9001 rustfs/rustfs:latest
```

(The console is on `http://127.0.0.1:9001` — worth a look while the
tour runs.) Then, from the repository root:

```bash
cargo run -p s3_object_storage             # the guided tour
cargo run -p s3_object_storage -- --serve  # the file API, for real, on :3003
```

The lesson reads these env vars when you set them; without them, it
uses the container above:

| Variable | Default | Points at |
|---|---|---|
| `S3_ENDPOINT_URL` | `http://127.0.0.1:9000` | the S3 server |
| `S3_REGION` | `us-east-1` | signing region (any value works locally) |
| `S3_ACCESS_KEY_ID` | `rustdemo` | access key |
| `S3_SECRET_ACCESS_KEY` | `rustdemo123` | secret key |
| `S3_BUCKET` | `rustdemo-lesson20` | the bucket the tour uses |

To point at real AWS: set the keys from `~/.aws/credentials` (never
hardcoded), drop `endpoint_url`/`force_path_style` in `build_client`,
and pick a bucket you own. Nothing listening on the endpoint → the
lesson prints the setup commands and exits. (Or press the run button
next to `main` in RustRover.)

## Exercises

1. **The builder typo.** In `put_and_head()`, uncomment the
   `.buckett(..)` probe and build. rustc catches the misspelling before
   anything touches the network:
   ``error[E0599]: no method named `buckett` found for struct ``
   ``HeadBucketFluentBuilder` in the current scope`` — and suggests
   `bucket`. The fluent builder is the same method-chaining pattern as
   Lesson 16's Router; typos die at compile time. Comment it back.
2. **The missing-key unwrap.** In `missing_object()`, uncomment the
   `.unwrap()` probe and run. The panic carries the WHOLE error:
   ``called `Result::unwrap()` on an `Err` value: ServiceError(ServiceError { source: ``
   ``NoSuchKey(NoSuchKey { message: Some("The specified key does not exist."), ... }), raw: ``
   ``Response { status: StatusCode(404), ... } })``.
   Debugging gold, production poison — `match` the enum instead (the
   section above does). Comment it back.
3. **The missing bucket.** In `delete_is_idempotent()`, uncomment the
   probe: `list_objects_v2` on a bucket that doesn't exist.
   ``called `Result::unwrap()` on an `Err` value: ServiceError(ServiceError { source: ``
   ``NoSuchBucket(NoSuchBucket { message: Some("The specified bucket does not exist"), ... }), raw: ``
   ``Response { status: StatusCode(404), ... } })``.
   Note what `head_object` could NOT tell you this (HEAD carries no
   body — missing bucket and missing key are both a bare 404 there).
   Comment it back.
4. **The forged signature.** In `presigned_urls()`, uncomment the
   wrong-secret probe and run. Presigning succeeds (it's just math),
   then the raw GET comes back:
   `403 <?xml version="1.0" encoding="UTF-8"?><Error><Code>SignatureDoesNotMatch</Code><Message>The request signature we calculated does not match the signature you provided. ...</Message></Error>`
   — the server rejecting a signature computed with the wrong secret.
   Comment it back.
5. **Prefixes + pagination in the API.** `GET /files` lists the whole
   bucket in one page. Add `?prefix=` (axum `Query` extractor) and
   follow the `continuation_token` loop from section 4 so listings
   larger than `max_keys` come back complete. Verify through
   `--serve`: `curl "http://127.0.0.1:3003/files?prefix=docs/"`.
6. **Conditional GETs.** S3 stores an ETag per object; HTTP clients
   cache with `If-None-Match`. Make `download_file` accept that header
   (axum `HeaderMap`) and answer `304 Not Modified` (no body) when it
   matches the stored etag. Verify twice through `--serve`: first GET
   200 + `ETag` header, second with `-H 'If-None-Match: <etag>'` → 304.
7. **Batch delete (stretch).** `DeleteObjects` takes up to 1000 keys
   in ONE request. Add `DELETE /files` that reads
   `{"keys": ["a", "b", ...]}` from the JSON body (serde), deletes
   them all, and answers with the list of keys actually removed.
   Idempotency note: every key is "removed", whether or not it existed
   (section 6). Rerun the capstone self-test as your regression suite.

## What's next

Files finally have a home: rows in Postgres, blobs in S3, presigned
URLs so buckets never hand out credentials. But a server that answers
everyone gets hammered — crawlers, brute-force logins, one client
stuck in a retry loop. Lesson 21 takes up the bouncer's job: rate
limiting with Redis — fixed vs. sliding windows, a Lua script for
atomicity, budgets keyed on IP / User-Agent / user, and a middleware
that says 429 politely. (Authentication — *who* may do what — is
Lesson 22; until then the per-user budget runs behind a toy token
map.)