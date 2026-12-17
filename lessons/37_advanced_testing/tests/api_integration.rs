use std::sync::Arc;
use advanced_testing::{InMemoryOrderRepo, Order, build_api};
use axum::body::{self, Body};
use axum::http::{Method, Request, StatusCode, header};
use tower::ServiceExt;

#[tokio::test]
async fn integration_create_and_fetch_order_via_oneshot() {
    let repo = Arc::new(InMemoryOrderRepo::default());
    let app = build_api(Arc::clone(&repo));

    let create_req = Request::builder()
        .method(Method::POST)
        .uri("/orders")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"sku":"axum-guide","subtotal_cents":10000,"discount_percent":25}"#,
        ))
        .expect("req");

    let create_res = app.clone().oneshot(create_req).await.expect("oneshot");
    assert_eq!(create_res.status(), StatusCode::CREATED);
    let body_bytes = body::to_bytes(create_res.into_body(), 1024 * 64).await.expect("bytes");
    let created: Order = serde_json::from_slice(&body_bytes).expect("json");
    assert_eq!(created.total_cents, 7500);
    assert_eq!(repo.insert_call_count(), 1);

    let get_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/orders/{}", created.id))
        .body(Body::empty())
        .expect("req");
    let get_res = app.oneshot(get_req).await.expect("oneshot");
    assert_eq!(get_res.status(), StatusCode::OK);
}
