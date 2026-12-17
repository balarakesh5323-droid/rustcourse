// ============================================================================
// Lesson 20 — S3 object storage: buckets, keys, streams, signatures
// ============================================================================
//
// Run this lesson from the workspace root with:
//
//     cargo run -p s3_object_storage             # the guided tour
//     cargo run -p s3_object_storage -- --serve  # the real server
//
// BOTH MODES NEED A RUNNING S3-COMPATIBLE SERVER. Quickest way (Docker):
//
//     docker run -d --name rustdemo-rustfs \
//         -e RUSTFS_ACCESS_KEY=rustdemo -e RUSTFS_SECRET_KEY=rustdemo123 \
//         -p 9000:9000 -p 9001:9001 rustfs/rustfs:latest
//
// The lesson reads S3_ENDPOINT_URL / S3_REGION / S3_ACCESS_KEY_ID /
// S3_SECRET_ACCESS_KEY / S3_BUCKET when you set them; without them, it
// uses the RustFS container above. Nothing listening on the endpoint →
// the lesson prints the setup commands and exits (no stack trace).
//
// Lesson 19 gave the backend a database for ROWS. This lesson gives it
// a bucket for BLOBS — user files, images, backups, anything that
// isn't a row — through the S3 API, the lingua franca of object
// storage. The same code runs against real AWS or any S3-compatible
// server; only the endpoint and credentials change:
//
//   1. client + bucket bootstrap (head_bucket / create_bucket)
//   2. put_object + head_object — bytes in, metadata back
//   3. get_object — the body is a ByteStream, not a String
//   4. list_objects_v2 — prefixes, "folders", pagination
//   5. missing keys — NoSuchKey: classified, not panicked on
//   6. delete_object — idempotent (unlike Lesson 19's rows_affected)
//   7. multipart upload — big files, part by part
//   8. presigned URLs — hand the bucket to someone credential-less
//   9. capstone — an axum file server with State<Client>
//
// Callbacks:
//   - the router, extractors, State<T>      (Lessons 16/18/19)
//   - serde shapes: Json in, Json out       (Lesson 17)
//   - Result + `?`, matching error enums    (Lessons 7/8)
//   - oneshot-driven self-test, --serve     (Lessons 16/18/19)
//
// TWO MODES:
//
//   default      The guided tour: nine sections against a real server.
//                The tour resets the bucket first, so runs are
//                deterministic.
//   -- --serve   Skip the tour and serve the capstone API for real on
//                http://127.0.0.1:3003 until Ctrl-C.
//
// Each function below covers one concept. Read the comments, run the
// program, then try the exercises in README.md.
// ============================================================================

use std::time::Duration;

use aws_sdk_s3::Client;
use aws_sdk_s3::config::{Credentials, Region};
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::get_object::GetObjectError;
use aws_sdk_s3::operation::head_bucket::HeadBucketError;
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart};
use aws_smithy_types::byte_stream::ByteStream;
use axum::{
    Json, Router,
    body::Body,
    extract::{Multipart, Path, Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use tower::ServiceExt; // <- oneshot: the self-test harness (Lessons 16/18/19)

/// How long presigned URLs stay valid (sections 8 and 9).
const PRESIGN_VALID_FOR: Duration = Duration::from_secs(15 * 60);

#[tokio::main]
async fn main() {
    if std::env::args().any(|arg| arg == "--serve") {
        serve_for_real().await;
        return;
    }

    let cfg = lesson_config();
    ensure_server_is_up(&cfg);

    let client = build_client(&cfg);

    client_and_bucket(&client, &cfg).await;
    put_and_head(&client, &cfg).await;
    get_object_stream(&client, &cfg).await;
    list_objects(&client, &cfg).await;
    missing_object(&client, &cfg).await;
    delete_is_idempotent(&client, &cfg).await;
    multipart_upload(&client, &cfg).await;
    presigned_urls(&client, &cfg).await;
    capstone(&client, &cfg).await;

    println!("That's object storage: buckets, keys, streams, signatures.");
    println!("    cargo run -p s3_object_storage -- --serve");
    println!();
    println!("\nLesson complete — now open README.md and try the exercises!");
}

/// THE CLIENT AND THE BUCKET — every S3 app starts here:
///
///   1. A CLIENT built from an endpoint + region + credentials. The SDK
///      speaks HTTP to whatever talks S3 — real AWS, RustFS, MinIO —
///      so the same code follows you between them.
///   2. A BUCKET — the top-level namespace every key lives under.
///      head_bucket asks "does it exist?"; create_bucket makes it.
///
/// Then a slate reset (list everything, delete everything) so every
/// run of the tour starts from the same state — Lesson 19's
/// TRUNCATE ... RESTART IDENTITY, object-storage edition.
async fn client_and_bucket(client: &Client, cfg: &Config) {
    println!("== 1. The client and the bucket ==");

    println!(
        "  endpoint: {}   region: {}   bucket: {}",
        cfg.endpoint, cfg.region, cfg.bucket
    );
    println!("  (override with S3_ENDPOINT_URL / S3_REGION / S3_BUCKET;");
    println!("   keys with S3_ACCESS_KEY_ID / S3_SECRET_ACCESS_KEY)");

    match client.head_bucket().bucket(&cfg.bucket).send().await {
        Ok(_) => println!("  head_bucket -> {} already exists", cfg.bucket),
        Err(err) => match err.as_service_error() {
            Some(HeadBucketError::NotFound(_)) => {
                client
                    .create_bucket()
                    .bucket(&cfg.bucket)
                    .send()
                    .await
                    .expect("create_bucket");
                println!("  head_bucket -> NotFound, so create_bucket made it");
            }
            _ => {
                eprintln!("head_bucket failed: {err}");
                eprintln!("are S3_ACCESS_KEY_ID / S3_SECRET_ACCESS_KEY right for this server?");
                std::process::exit(1);
            }
        },
    }

    clean_slate(client, cfg).await;

    println!();
    println!("force_path_style is ON (see build_client): the bucket rides in the");
    println!("PATH — http://host:9000/bucket/key — because local S3 servers don't");
    println!("own DNS for bucket.virtual-hosted-style names. Real AWS doesn't need it.");

    println!();
}

/// PUT + HEAD — S3's two most basic calls. put_object stores bytes
/// (with a content type and optional user metadata); head_object reads
/// an object's METADATA without downloading the body.
///
/// There is no "update" in S3: put_object with an existing key
/// REPLACES the whole object. Lesson 19's UPDATE ... RETURNING has no
/// S3 twin — you rewrite the blob.
async fn put_and_head(client: &Client, cfg: &Config) {
    println!("== 2. put_object + head_object: bytes in, metadata back ==");

    let greeting = b"hello from lesson 20 - objects are bytes + metadata";
    client
        .put_object()
        .bucket(&cfg.bucket)
        .key("greeting.txt")
        .content_type("text/plain; charset=utf-8")
        .metadata("author", "rustdemo")
        .body(ByteStream::from(greeting.to_vec()))
        .send()
        .await
        .expect("put_object");
    println!("  put greeting.txt ({} bytes)", greeting.len());

    let head = client
        .head_object()
        .bucket(&cfg.bucket)
        .key("greeting.txt")
        .send()
        .await
        .expect("head_object");
    println!(
        "  head_object: {} bytes, content-type {:?}",
        head.content_length().unwrap_or_default(),
        head.content_type().unwrap_or("?")
    );
    println!("  etag: {:?}", head.e_tag().unwrap_or("?"));
    println!("  user metadata: {:?}", head.metadata());

    println!();
    println!("HEAD returns headers only — no body — which is why it's the cheap");
    println!("way to ask \"what is this object?\" (size, type, etag, metadata).");
    println!("Every field is an Option: headers can be absent, and the SDK says so.");

    // Exercise 1: the fluent builder is just methods — the same pattern
    // as Lesson 16's Router — so a misspelling is caught by rustc
    // before anything touches the network. Uncomment and build (then
    // comment it back):
    //
    // let _ = client.head_bucket().buckett(&cfg.bucket).send();
    // -> error[E0599]: no method named `buckett` found for struct
    //    `HeadBucketFluentBuilder` in the current scope
    //    (rustc even suggests: `bucket` with a similar name)

    println!();
}

/// GET — and the moment S3 stops being "fetch a row" and starts being
/// "stream a file". The response body is a ByteStream: chunks pulled
/// off the wire as they arrive. For small objects, collect() is the
/// pragmatic move; section 9 pipes one straight into an HTTP response
/// without ever holding the whole thing in memory.
async fn get_object_stream(client: &Client, cfg: &Config) {
    println!("== 3. get_object: the body is a ByteStream ==");

    let out = client
        .get_object()
        .bucket(&cfg.bucket)
        .key("greeting.txt")
        .send()
        .await
        .expect("get_object");

    // `out.body` is a pub field holding the ByteStream — moving it out
    // hands us ownership of the stream:
    let bytes = out
        .body
        .collect()
        .await
        .expect("read the body")
        .into_bytes();
    println!(
        "  collected {} bytes: {:?}",
        bytes.len(),
        String::from_utf8_lossy(&bytes).trim_end()
    );

    println!();
    println!("collect() buffers the whole object — fine for a greeting, wrong for");
    println!("a 10 GiB video. ByteStream also offers try_next() (chunk by chunk)");
    println!("and into_async_read(); section 9 turns it into an axum response body.");

    println!();
}

/// LISTING — and the biggest mental shift in this lesson: S3 is FLAT.
/// There are no folders, no directories, no recursion. There are keys
/// (strings) and one list operation. "Folders" are an illusion painted
/// over flat keys by two list parameters:
///
///   prefix     keep only the keys starting with this string
///   delimiter  roll keys sharing everything past the next delimiter
///              into CommonPrefixes — the "folders"
///
/// Plus pagination: one response carries at most max_keys entries.
async fn list_objects(client: &Client, cfg: &Config) {
    println!("== 4. list_objects_v2: prefixes, \"folders\", pagination ==");

    // Seed a little "file tree" — six keys, no folders in sight:
    let seeds: [(&str, &[u8]); 6] = [
        ("docs/readme.md", b"# lesson 20 docs"),
        ("docs/notes.txt", b"scratch notes"),
        ("docs/deep/intro.md", b"an intro, one level deeper"),
        ("images/logo.png", b"\x89PNG-fake-bytes"),
        ("images/photo.jpg", b"\xff\xd8-fake-jpeg-bytes"),
        ("top-level.txt", b"not in any folder"),
    ];
    for (key, body) in seeds {
        client
            .put_object()
            .bucket(&cfg.bucket)
            .key(key)
            .body(ByteStream::from(body.to_vec()))
            .send()
            .await
            .expect("seed object");
    }
    println!("  seeded 6 keys under docs/, images/, and the root");

    // PREFIX — a string filter over the (lexically sorted) keys:
    let flat = client
        .list_objects_v2()
        .bucket(&cfg.bucket)
        .prefix("docs/")
        .send()
        .await
        .expect("list with prefix");
    println!("  prefix \"docs/\":");
    for object in flat.contents() {
        println!(
            "    {:<22} {:>5} bytes",
            object.key().unwrap_or("?"),
            object.size().unwrap_or_default()
        );
    }

    // DELIMITER — everything past the next "/" collapses into a common
    // prefix. THIS is where "folders" come from:
    let grouped = client
        .list_objects_v2()
        .bucket(&cfg.bucket)
        .delimiter("/")
        .send()
        .await
        .expect("list with delimiter");
    println!("  delimiter \"/\" — objects at this level:");
    for object in grouped.contents() {
        println!(
            "    {:<22} {:>5} bytes",
            object.key().unwrap_or("?"),
            object.size().unwrap_or_default()
        );
    }
    println!("  delimiter \"/\" — \"folders\" (common prefixes):");
    for folder in grouped.common_prefixes() {
        println!("    {}", folder.prefix().unwrap_or("?"));
    }

    // PAGINATION — ask for 2 keys at a time and follow the token until
    // the server says it's done. This is the loop every real "list
    // everything" tool runs (clean_slate at the bottom uses it too).
    let mut token: Option<String> = None;
    let mut pages = 0;
    let mut total = 0;
    loop {
        let mut request = client.list_objects_v2().bucket(&cfg.bucket).max_keys(2);
        if let Some(token) = &token {
            request = request.continuation_token(token.clone());
        }
        let page = request.send().await.expect("list one page");
        pages += 1;
        total += page.contents().len();
        println!(
            "  page {pages}: {} key(s), truncated = {:?}",
            page.contents().len(),
            page.is_truncated().unwrap_or(false)
        );
        token = page.next_continuation_token().map(str::to_owned);
        if token.is_none() {
            break;
        }
    }
    println!("  {} key(s) over {pages} page(s) of 2", total);

    println!();
    println!("Keys come back in LEXICAL order — prefix scans are cheap, and the");
    println!("pagination token is opaque: never parse it, just hand it back.");

    println!();
}

/// MISSING KEYS — the error you'll meet most in any storage API, and
/// the SDK's answer: an error ENUM per operation. GetObjectError has
/// two real variants (NoSuchKey, InvalidObjectState) — match them like
/// any other enum (Lesson 7). A missing key is a 404 in waiting:
/// section 9 maps it to one.
///
/// One wrinkle worth knowing: HEAD requests can't carry a body, so a
/// missing key over head_object is indistinguishable from a missing
/// BUCKET (both are a bare 404). GET-style ops (get_object,
/// list_objects_v2) return the real error code — exercise 3 shows.
async fn missing_object(client: &Client, cfg: &Config) {
    println!("== 5. Missing keys: NoSuchKey, classified ==");

    let err = client
        .get_object()
        .bucket(&cfg.bucket)
        .key("does/not/exist.txt")
        .send()
        .await
        .expect_err("a missing key MUST fail");

    match err.as_service_error() {
        Some(GetObjectError::NoSuchKey(_)) => {
            println!("  get_object(does/not/exist.txt) -> service error: NoSuchKey");
            println!("  (a 404 in waiting — section 9 maps it to one)");
        }
        other => println!("  unexpected error shape: {other:?}"),
    }

    println!();
    println!("as_service_error() hands back the operation's error ENUM without");
    println!("consuming the SdkError — match it, don't unwrap it (exercise 2).");

    // Exercise 2: unwrap the missing-key error and read what the SDK's
    // own Debug formatting says (then comment it back):
    //
    // client.get_object().bucket(&cfg.bucket).key("does/not/exist.txt")
    //     .send().await.unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    ServiceError(ServiceError { source: NoSuchKey(NoSuchKey {
    //    message: Some("The specified key does not exist."), ... }),
    //    raw: Response { status: StatusCode(404), ... } })
    //
    // The whole request+response in one blob: useful while debugging,
    // unusable in production — match the enum instead (above).

    println!();
}

/// DELETE — idempotent, and that's a feature. Contrast Lesson 19:
/// rows_affected() answered 1 then 0. S3 answers OK to BOTH deletes:
/// DELETE states the desired END STATE ("this key must not exist"),
/// and the bucket agrees whether or not the key was there. Retries,
/// double-clicks, concurrent workers — all safe by construction.
async fn delete_is_idempotent(client: &Client, cfg: &Config) {
    println!("== 6. delete_object: idempotent by design ==");

    client
        .put_object()
        .bucket(&cfg.bucket)
        .key("temp.txt")
        .body(ByteStream::from(b"delete me".to_vec()))
        .send()
        .await
        .expect("put temp.txt");

    client
        .delete_object()
        .bucket(&cfg.bucket)
        .key("temp.txt")
        .send()
        .await
        .expect("delete temp.txt");
    println!("  delete temp.txt       -> Ok");

    client
        .delete_object()
        .bucket(&cfg.bucket)
        .key("temp.txt")
        .send()
        .await
        .expect("delete temp.txt again");
    println!("  delete temp.txt again -> Ok (it was already gone)");

    println!();
    println!("Lesson 19's rows_affected() said 1 then 0 — SQL counts changes.");
    println!("S3 counts nothing: \"this key must not exist\" IS the contract.");

    // Exercise 3: the BUCKET-level error. list_objects_v2 is a
    // GET-style op, so it returns a real error code even for a missing
    // bucket (then comment it back):
    //
    // client.list_objects_v2().bucket("no-such-bucket-here").send().await.unwrap();
    // -> panic: called `Result::unwrap()` on an `Err` value:
    //    ServiceError(ServiceError { source: NoSuchBucket(NoSuchBucket {
    //    message: Some("The specified bucket does not exist"), ... }),
    //    raw: Response { status: StatusCode(404), ... } })
    //
    // Contrast head_object, which CAN'T tell you this: HEAD responses
    // carry no body, so missing-bucket and missing-key both arrive as
    // a bare 404. The operation's error enum knows what's tellable.

    println!();
}

/// MULTIPART UPLOAD — S3's single PUT caps at 5 GiB; beyond that (and
/// for parallel or resumable uploads) there's multipart: open an
/// upload, push parts independently, then complete. Every part except
/// the last must be at least 5 MiB.
///
/// The flow: create_multipart_upload -> upload_part (xN, any order,
/// any time) -> complete_multipart_upload with the part list. If
/// anything fails mid-way, abort_multipart_upload frees the orphaned
/// parts — they're billed until you do.
async fn multipart_upload(client: &Client, cfg: &Config) {
    println!("== 7. Multipart upload: big files, part by part ==");

    const PART_SIZE: usize = 5 * 1024 * 1024; // S3's minimum part size

    let created = client
        .create_multipart_upload()
        .bucket(&cfg.bucket)
        .key("big/ledger.bin")
        .content_type("application/octet-stream")
        .send()
        .await
        .expect("create_multipart_upload");
    let upload_id = created
        .upload_id()
        .expect("the server hands back an upload id")
        .to_owned();
    println!("  create_multipart_upload -> upload id {upload_id}");

    // Two 5 MiB parts, uploaded independently (in production: in
    // parallel, from however many tasks you like):
    let mut parts = Vec::new();
    for (number, chunk) in [vec![0xAA; PART_SIZE], vec![0xBB; PART_SIZE]]
        .into_iter()
        .enumerate()
    {
        let number = number as i32 + 1;
        let part = client
            .upload_part()
            .bucket(&cfg.bucket)
            .key("big/ledger.bin")
            .upload_id(&upload_id)
            .part_number(number)
            .body(ByteStream::from(chunk))
            .send()
            .await
            .expect("upload_part");
        println!(
            "  part {number} (5 MiB) uploaded, etag {:?}",
            part.e_tag().unwrap_or("?")
        );
        parts.push(
            CompletedPart::builder()
                .e_tag(
                    part.e_tag()
                        .expect("each part comes back with an etag")
                        .to_owned(),
                )
                .part_number(number)
                .build(),
        );
    }

    // complete stitches the parts together, server-side, into one object:
    let completed = client
        .complete_multipart_upload()
        .bucket(&cfg.bucket)
        .key("big/ledger.bin")
        .upload_id(&upload_id)
        .multipart_upload(
            CompletedMultipartUpload::builder()
                .set_parts(Some(parts))
                .build(),
        )
        .send()
        .await
        .expect("complete_multipart_upload");
    println!(
        "  complete_multipart_upload -> etag {:?} (note the -2: one per part)",
        completed.e_tag().unwrap_or("?")
    );

    let head = client
        .head_object()
        .bucket(&cfg.bucket)
        .key("big/ledger.bin")
        .send()
        .await
        .expect("head the assembled object");
    println!(
        "  head_object: {} bytes = 2 x 5 MiB parts, stitched server-side",
        head.content_length().unwrap_or_default()
    );

    println!();
    println!("Parts upload in parallel and independently; complete assembles");
    println!("them. The etag of a multipart object is NOT one MD5 — it's a");
    println!("fingerprint of the part etags, suffixed with the part count.");

    println!();
}

/// PRESIGNED URLs — the SDK signs a request FOR SOMEONE ELSE: the
/// signature (method + path + query + expiry) travels in the query
/// string, and the secret access key never leaves the server. Anyone
/// holding the URL can do that ONE operation on that ONE key until it
/// expires — no credentials, no SDK, not even Rust. A browser is just
/// another raw HTTP client.
async fn presigned_urls(client: &Client, cfg: &Config) {
    println!("== 8. Presigned URLs: hand the bucket to someone credential-less ==");

    // A presigned GET — verified below with raw HTTP over a TcpStream:
    let download = client
        .get_object()
        .bucket(&cfg.bucket)
        .key("greeting.txt")
        .customize()
        .presigned(
            PresigningConfig::expires_in(PRESIGN_VALID_FOR).expect("15 minutes is a sane expiry"),
        )
        .await
        .expect("presign a download URL");
    println!("  presigned GET  -> {}", trunc(download.uri(), 92));

    let (host_port, target) = split_url(download.uri());
    let (status, body) =
        raw_http("GET", &host_port, &target, &[], &[]).expect("the raw GET should complete");
    println!(
        "  raw GET (no SDK) -> {status}, {} bytes: {:?}",
        body.len(),
        body.trim_end()
    );

    // A presigned PUT — same trick, other direction. Hand an upload URL
    // to a browser / phone / CI job that will never see the secret:
    let upload = client
        .put_object()
        .bucket(&cfg.bucket)
        .key("uploads/from-browser.txt")
        .customize()
        .presigned(
            PresigningConfig::expires_in(PRESIGN_VALID_FOR).expect("15 minutes is a sane expiry"),
        )
        .await
        .expect("presign an upload URL");
    println!("  presigned PUT  -> {}", trunc(upload.uri(), 92));

    let payload = b"uploaded through a presigned PUT - no credentials anywhere";
    let (host_port, target) = split_url(upload.uri());
    let (status, _) =
        raw_http("PUT", &host_port, &target, &[], payload).expect("the raw PUT should complete");
    println!("  raw PUT (no SDK) -> {status} ({} bytes)", payload.len());

    // And prove it landed:
    let read_back = client
        .get_object()
        .bucket(&cfg.bucket)
        .key("uploads/from-browser.txt")
        .send()
        .await
        .expect("get the presigned upload");
    let bytes = read_back
        .body
        .collect()
        .await
        .expect("read it back")
        .into_bytes();
    println!(
        "  read back via SDK -> {} bytes, identical: {}",
        bytes.len(),
        &bytes[..] == payload
    );

    println!();
    println!("The signature covers method + path + query + expiry. Change ANY of");
    println!("it — or wait past the expiry — and the server answers 403.");

    // Exercise 4: the 403, with proof. Presign with the WRONG secret
    // and fetch the URL raw (then comment it back):
    //
    // let mut wrong = lesson_config();
    // wrong.secret_key = "not-the-real-secret".to_string();
    // let wrong_client = build_client(&wrong);
    // let bad = wrong_client
    //     .get_object()
    //     .bucket(&cfg.bucket)
    //     .key("greeting.txt")
    //     .customize()
    //     .presigned(
    //         PresigningConfig::expires_in(Duration::from_secs(60)).expect("sane"),
    //     )
    //     .await
    //     .expect("presigning itself succeeds - it's just math");
    // let (host_port, target) = split_url(bad.uri());
    // let (status, body) = raw_http("GET", &host_port, &target, &[], &[]).unwrap();
    // println!("{status} {body}");
    // -> 403 <?xml version="1.0" encoding="UTF-8"?><Error><Code>SignatureDoesNotMatch</Code>
    //    <Message>The request signature we calculated does not match the signature you
    //    provided. ...</Message></Error>
    //
    // Presigning is pure math — a wrong secret still "presigns fine";
    // the SERVER is what rejects the signature, with a 403.

    println!();
}

/// CAPSTONE — the Lesson 19 pattern, object-storage edition: an axum
/// app whose State is the S3 client, with the whole CRUD file API:
///
///   GET    /health             liveness
///   POST   /files              multipart upload   (201)
///   GET    /files              list the bucket    (200 JSON)
///   GET    /files/{key}        download, streamed (200 / 404 JSON)
///   DELETE /files/{key}        delete, idempotent (204)
///   GET    /presigned/{key}    credential-less download URL (200 JSON)
///
/// The self-test drives the router oneshot (tower, Lessons 16/18/19) —
/// and fetches the presigned URL RAW over TCP to prove the signature
/// works outside this process.
async fn capstone(client: &Client, cfg: &Config) {
    println!("== 9. Capstone: an axum file server on top of S3 ==");

    let app = build_capstone(AppState {
        client: client.clone(),
        bucket: cfg.bucket.clone(),
    });

    show(app.clone(), Method::GET, "/health", None, Vec::new()).await;

    // Upload through the multipart endpoint — the body is hand-rolled
    // here because the self-test IS the client (no browser in sight):
    let boundary = "rustdemo20boundary";
    let payload: Vec<u8> = b"uploaded through the capstone multipart handler".to_vec();
    let content_type = format!("multipart/form-data; boundary={boundary}");
    show(
        app.clone(),
        Method::POST,
        "/files",
        Some(content_type.as_str()),
        multipart_body(boundary, "file", "via-capstone.txt", "text/plain", &payload),
    )
    .await;

    show(app.clone(), Method::GET, "/files", None, Vec::new()).await;
    show(
        app.clone(),
        Method::GET,
        "/files/uploads/via-capstone.txt",
        None,
        Vec::new(),
    )
    .await;

    // The presigned endpoint hands out a URL; fetch it RAW to prove the
    // signature works outside this process. (This lesson has no
    // serde_json — the URL is sliced out of the JSON by hand. Fine for
    // a tutorial self-test; use a real parser elsewhere.)
    let (_, body) = hit(
        app.clone(),
        &Method::GET,
        "/presigned/greeting.txt",
        None,
        Vec::new(),
    )
    .await;
    let url = body
        .split("\"url\":\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_default()
        .to_string();
    let (host_port, target) = split_url(&url);
    let (status, fetched) =
        raw_http("GET", &host_port, &target, &[], &[]).expect("fetch the presigned URL");
    println!(
        "  raw GET of the presigned URL -> {status}, {} bytes",
        fetched.len()
    );

    show(
        app.clone(),
        Method::DELETE,
        "/files/uploads/via-capstone.txt",
        None,
        Vec::new(),
    )
    .await;
    show(
        app,
        Method::GET,
        "/files/uploads/via-capstone.txt",
        None,
        Vec::new(),
    )
    .await;

    println!();
    println!("  (exercises 5-7 in README.md extend this API — the self-test");
    println!("   above is your regression suite: rerun after every change.)");

    println!();
}

/// SERVE MODE — `cargo run -p s3_object_storage -- --serve`. Same
/// router as the capstone, real TCP on port 3003 (3000 is Lesson 16's,
/// 3001 Lesson 18's, 3002 Lesson 19's). Runs until Ctrl-C.
async fn serve_for_real() {
    let cfg = lesson_config();
    ensure_server_is_up(&cfg);
    let client = build_client(&cfg);

    let app = build_capstone(AppState {
        client,
        bucket: cfg.bucket.clone(),
    });

    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3003").await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not bind 127.0.0.1:3003: {err}");
            eprintln!("is another server already listening? free the port, or change it here");
            std::process::exit(1);
        }
    };

    println!("== Serving for real (S3-backed) ==");
    println!();
    println!("  GET    /health               liveness");
    println!("  POST   /files                multipart upload (field 'file')");
    println!("  GET    /files                list the bucket");
    println!("  GET    /files/{{key}}          download (streamed from S3)");
    println!("  DELETE /files/{{key}}          delete (idempotent — always 204)");
    println!("  GET    /presigned/{{key}}      presigned download URL (15 min)");
    println!();
    println!("  bucket: {}  @  {}", cfg.bucket, cfg.endpoint);
    println!();
    println!("  try:  curl -F \"file=@notes.txt\" http://127.0.0.1:3003/files");
    println!();
    println!("serving on http://127.0.0.1:3003 — Ctrl-C to stop");

    axum::serve(listener, app).await.unwrap();
}

// ============================================================================
// The capstone's JSON shapes and error contract (Lessons 17/19's patterns)
// ============================================================================

/// One entry of the bucket listing.
#[derive(Serialize)]
struct FileMeta {
    key: String,
    size: i64,
    last_modified: String,
}

/// What POST /files answers with.
#[derive(Serialize)]
struct Uploaded {
    key: String,
    size: i64,
}

/// What GET /presigned/{key} answers with.
#[derive(Serialize)]
struct PresignedLink {
    url: String,
    expires_in_seconds: u64,
}

/// One JSON error shape for the whole API (Lesson 19's).
#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

/// The error contract of the capstone: NotFound -> 404, BadInput ->
/// 400, anything from S3 -> 500. Same shape Lesson 19 built — only
/// the storage layer changed.
#[derive(Debug)]
enum ApiError {
    NotFound(String),
    BadInput(String),
    S3(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotFound(what) => (StatusCode::NOT_FOUND, what),
            ApiError::BadInput(what) => (StatusCode::BAD_REQUEST, what),
            ApiError::S3(what) => (StatusCode::INTERNAL_SERVER_ERROR, what),
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}

// ============================================================================
// The capstone app — an axum file server with State<Client>
// ============================================================================

/// The state: the S3 client IS object storage's connection pool —
/// Clone, cheap (an Arc inside), usable from every handler at once.
#[derive(Clone)]
struct AppState {
    client: Client,
    bucket: String,
}

fn build_capstone(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/files", get(list_files).post(upload_file))
        .route("/files/{*key}", get(download_file).delete(remove_file))
        .route("/presigned/{*key}", get(presign_download))
        .fallback(not_found_json)
        .with_state(state)
}

async fn health() -> &'static str {
    "ok"
}

/// POST /files — multipart upload. The client sends
/// `multipart/form-data`; axum's Multipart extractor streams the
/// fields through, and we pipe the file part straight into put_object.
async fn upload_file(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<Uploaded>), ApiError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| ApiError::BadInput(format!("malformed multipart body: {err}")))?
    {
        if field.name() == Some("file") {
            // Borrow the metadata FIRST — field.bytes() consumes it:
            let file_name = field.file_name().unwrap_or("upload.bin").to_string();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|err| ApiError::BadInput(format!("could not read field: {err}")))?;
            let size = bytes.len() as i64;

            let key = format!("uploads/{file_name}");
            state
                .client
                .put_object()
                .bucket(&state.bucket)
                .key(&key)
                .content_type(content_type)
                .body(bytes.into())
                .send()
                .await
                .map_err(|err| ApiError::S3(err.to_string()))?;

            return Ok((StatusCode::CREATED, Json(Uploaded { key, size })));
        }
    }
    Err(ApiError::BadInput(
        "no field named 'file' in the multipart body".into(),
    ))
}

/// GET /files — the whole bucket, as JSON. (Exercise 5 adds ?prefix=.)
async fn list_files(State(state): State<AppState>) -> Result<Json<Vec<FileMeta>>, ApiError> {
    let out = state
        .client
        .list_objects_v2()
        .bucket(&state.bucket)
        .send()
        .await
        .map_err(|err| ApiError::S3(err.to_string()))?;

    let files = out
        .contents()
        .iter()
        .map(|object| FileMeta {
            key: object.key().unwrap_or_default().to_string(),
            size: object.size().unwrap_or_default(),
            last_modified: object
                .last_modified()
                .map(|time| time.to_string())
                .unwrap_or_default(),
        })
        .collect();

    Ok(Json(files))
}

/// GET /files/{key} — download, STREAMED. The ByteStream from S3 is
/// adapted into a TryStream and handed to axum's Body: chunks flow
/// from the bucket to the client without the server ever holding the
/// whole object. (Exercise 6 adds If-None-Match -> 304.)
async fn download_file(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Response, ApiError> {
    // `{*key}` captures the rest of the path — slashes included —
    // with a leading "/" we trim off:
    let key = key.trim_start_matches('/');

    let out = state
        .client
        .get_object()
        .bucket(&state.bucket)
        .key(key)
        .send()
        .await
        .map_err(classify_get_error)?;

    // Read the metadata BEFORE moving the body out (partial moves!):
    let content_type = out
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_string();
    let etag = out.e_tag().map(str::to_string);
    let length = out.content_length();

    // The streaming adapter: try_unfold pulls one chunk per poll from
    // the ByteStream and yields it downstream — the object never sits
    // fully in memory:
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

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type).expect("S3 content types are valid header values"),
    );
    if let Some(etag) = &etag {
        headers.insert(
            header::ETAG,
            HeaderValue::from_str(etag).expect("S3 etags are valid header values"),
        );
    }
    if let Some(length) = length {
        headers.insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_str(&length.to_string()).expect("lengths are valid header values"),
        );
    }

    Ok((StatusCode::OK, headers, body).into_response())
}

/// SdkError<GetObjectError> -> ApiError. as_service_error() (not
/// into_service_error()) so a connector failure can't panic the
/// handler:
fn classify_get_error(err: SdkError<GetObjectError>) -> ApiError {
    match err.as_service_error() {
        Some(GetObjectError::NoSuchKey(_)) => ApiError::NotFound("no object with that key".into()),
        _ => ApiError::S3(err.to_string()),
    }
}

/// DELETE /files/{key} — idempotent (section 6): always 204, whether
/// the key was there or not.
async fn remove_file(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<StatusCode, ApiError> {
    let key = key.trim_start_matches('/');
    state
        .client
        .delete_object()
        .bucket(&state.bucket)
        .key(key)
        .send()
        .await
        .map_err(|err| ApiError::S3(err.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}

/// GET /presigned/{key} — hand out a credential-less download URL
/// (section 8). Presigning is pure math: it never checks the object
/// exists, and the URL works until it expires — or ever.
async fn presign_download(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<PresignedLink>, ApiError> {
    let key = key.trim_start_matches('/');
    let expiry = PresigningConfig::expires_in(PRESIGN_VALID_FOR)
        .map_err(|err| ApiError::S3(err.to_string()))?;
    let request = state
        .client
        .get_object()
        .bucket(&state.bucket)
        .key(key)
        .customize()
        .presigned(expiry)
        .await
        .map_err(|err| ApiError::S3(err.to_string()))?;

    Ok(Json(PresignedLink {
        url: request.uri().to_string(),
        expires_in_seconds: PRESIGN_VALID_FOR.as_secs(),
    }))
}

async fn not_found_json(uri: Uri) -> (StatusCode, Json<ErrorBody>) {
    (
        StatusCode::NOT_FOUND,
        Json(ErrorBody {
            error: format!("no route for {uri}"),
        }),
    )
}

// ============================================================================
// Helpers — config, the raw HTTP toolkit, and the testing harness
// ============================================================================

/// One env var or the lesson default (Lesson 19's pattern).
fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Everything the lesson needs to know about "where the bucket lives".
struct Config {
    endpoint: String,
    region: String,
    access_key: String,
    secret_key: String,
    bucket: String,
}

fn lesson_config() -> Config {
    Config {
        endpoint: env_or("S3_ENDPOINT_URL", "http://127.0.0.1:9000"),
        region: env_or("S3_REGION", "us-east-1"),
        access_key: env_or("S3_ACCESS_KEY_ID", "rustdemo"),
        secret_key: env_or("S3_SECRET_ACCESS_KEY", "rustdemo123"),
        bucket: env_or("S3_BUCKET", "rustdemo-lesson20"),
    }
}

/// THE CLIENT — built by hand instead of with aws-config, so the lesson
/// shows EVERY knob: endpoint, region, credentials, path style.
///
/// Pointing at real AWS: delete the endpoint_url and force_path_style
/// lines and let the SDK's default resolution take over — then the
/// credentials come from ~/.aws/credentials or IAM, which is where
/// they belong in production anyway.
fn build_client(cfg: &Config) -> Client {
    let credentials = Credentials::new(
        cfg.access_key.clone(),
        cfg.secret_key.clone(),
        None,       // no session token
        None,       // no expiry — these keys don't rotate
        "rustdemo", // provider name, for logs
    );

    let config = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new(cfg.region.clone()))
        .credentials_provider(credentials)
        .endpoint_url(cfg.endpoint.clone())
        // Local S3 servers (RustFS, MinIO) don't own DNS for
        // bucket.host.com — put the bucket in the PATH instead:
        // http://host:9000/bucket/key
        .force_path_style(true)
        .build();

    Client::from_conf(config)
}

/// "http://127.0.0.1:9000" -> "127.0.0.1:9000"
fn host_port_from_endpoint(endpoint: &str) -> String {
    endpoint
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .trim_end_matches('/')
        .to_string()
}

fn server_is_up(host_port: &str) -> bool {
    use std::net::ToSocketAddrs;

    host_port
        .to_socket_addrs()
        .ok()
        .and_then(|mut addrs| addrs.next())
        .map(|addr| std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok())
        .unwrap_or(false)
}

/// A lesson should tell you what's missing, not stack-trace at you
/// (Lesson 19's pattern).
fn ensure_server_is_up(cfg: &Config) {
    let host_port = host_port_from_endpoint(&cfg.endpoint);
    if server_is_up(&host_port) {
        return;
    }

    eprintln!("nothing is listening on {host_port} — this lesson needs an S3-compatible server.");
    eprintln!();
    eprintln!("start RustFS (Docker):");
    eprintln!(
        "  docker run -d --name rustdemo-rustfs -e RUSTFS_ACCESS_KEY=rustdemo -e RUSTFS_SECRET_KEY=rustdemo123 -p 9000:9000 -p 9001:9001 rustfs/rustfs:latest"
    );
    eprintln!();
    eprintln!("or point the lesson at any S3-compatible endpoint:");
    eprintln!("  PowerShell:  $env:S3_ENDPOINT_URL = \"http://host:9000\"");
    eprintln!("  bash:        export S3_ENDPOINT_URL=http://host:9000");
    eprintln!("  (plus S3_ACCESS_KEY_ID / S3_SECRET_ACCESS_KEY / S3_BUCKET / S3_REGION)");
    std::process::exit(1);
}

/// "http://host:9000/bucket/key?query" -> ("host:9000", "/bucket/key?query")
fn split_url(url: &str) -> (String, String) {
    let without_scheme = url
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    match without_scheme.find('/') {
        Some(slash) => (
            without_scheme[..slash].to_string(),
            without_scheme[slash..].to_string(),
        ),
        None => (without_scheme.to_string(), "/".to_string()),
    }
}

/// One raw HTTP/1.1 request over a TcpStream — no SDK, no reqwest, no
/// dependencies: enough to prove a presigned URL works for ANY client
/// (a browser is just another raw HTTP client). Returns (status, body).
fn raw_http(
    method: &str,
    host_port: &str,
    target: &str,
    extra_headers: &[(&str, &str)],
    body: &[u8],
) -> std::io::Result<(u16, String)> {
    use std::io::{Read, Write};

    let mut stream = std::net::TcpStream::connect(host_port)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;

    let mut head = format!("{method} {target} HTTP/1.1\r\nHost: {host_port}\r\n");
    for (name, value) in extra_headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    ));

    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;

    // Read until the server closes (Connection: close) or the read
    // timeout fires — whichever comes first.
    let mut raw = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(err) => return Err(err),
        }
    }

    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|word| word.parse().ok())
        .unwrap_or(0);
    Ok((status, body.to_string()))
}

/// Hand-roll a multipart/form-data body — the self-test IS the client
/// here, no browser in sight (section 9's server parses this with
/// axum's Multipart extractor).
fn multipart_body(
    boundary: &str,
    field: &str,
    file_name: &str,
    content_type: &str,
    payload: &[u8],
) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    body.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"{field}\"; filename=\"{file_name}\"\r\n")
            .as_bytes(),
    );
    body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(payload);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

/// Shorten for display (presigned URLs carry long query strings).
fn trunc(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let head: String = text.chars().take(max).collect();
        format!("{head}...")
    }
}

/// Delete every object in the bucket so every run of the tour starts
/// from the same slate — Lesson 19's TRUNCATE ... RESTART IDENTITY,
/// object-storage edition. Runs the same list-and-follow-the-token
/// loop section 4 teaches, then deletes each key.
async fn clean_slate(client: &Client, cfg: &Config) {
    let mut token: Option<String> = None;
    let mut deleted = 0;
    loop {
        let mut request = client.list_objects_v2().bucket(&cfg.bucket);
        if let Some(token) = &token {
            request = request.continuation_token(token.clone());
        }
        let page = request.send().await.expect("list for the slate reset");
        for object in page.contents() {
            if let Some(key) = object.key() {
                client
                    .delete_object()
                    .bucket(&cfg.bucket)
                    .key(key)
                    .send()
                    .await
                    .expect("delete old object");
                deleted += 1;
            }
        }
        token = page.next_continuation_token().map(str::to_owned);
        if token.is_none() {
            break;
        }
    }
    if deleted > 0 {
        println!("  (slate reset: {deleted} object(s) from earlier runs deleted)");
    }
}

/// Fire ONE request at a router and read the response (Lesson 19's
/// oneshot trick — tower::ServiceExt, no TCP needed).
async fn drive(app: Router, request: Request) -> (StatusCode, String) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

/// The workhorse: fire a request with an optional content type and a
/// byte body (the multipart self-test needs binary bodies), get
/// (status, body).
async fn hit(
    app: Router,
    method: &Method,
    uri: &str,
    content_type: Option<&str>,
    body: Vec<u8>,
) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method.clone()).uri(uri);
    if let Some(content_type) = content_type {
        builder = builder.header(header::CONTENT_TYPE, content_type);
    }
    let request = builder.body(Body::from(body)).unwrap();
    drive(app, request).await
}

/// Fire a request AND print it as one line (Lesson 19's capstone
/// session, same idea — long bodies get truncated for readability).
async fn show(app: Router, method: Method, uri: &str, content_type: Option<&str>, body: Vec<u8>) {
    let (status, text) = hit(app, &method, uri, content_type, body).await;
    let shown = if text.is_empty() {
        "(no body)".to_string()
    } else if text.chars().count() > 110 {
        let head: String = text.chars().take(110).collect();
        format!("{head}...")
    } else {
        text
    };
    println!(
        "  {:<7} {:<36} -> {} {}",
        method.as_str(),
        uri,
        status,
        shown
    );
}
