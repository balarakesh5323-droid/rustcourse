use std::future::Future;
use std::sync::{Arc, Mutex};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

/// Computes an order total in cents after applying a clamped discount percentage (`0..=100`).
///
/// # Doctest Example
///
/// ```rust
/// use advanced_testing::apply_discount_cents;
///
/// assert_eq!(apply_discount_cents(10_000, 15), 8_500);
/// assert_eq!(apply_discount_cents(10_000, 150), 0); // clamped to 100%
/// ```
pub fn apply_discount_cents(subtotal_cents: u64, discount_percent: u8) -> u64 {
    let pct = u64::from(discount_percent.min(100));
    let discount = subtotal_cents.saturating_mul(pct) / 100;
    subtotal_cents.saturating_sub(discount)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub id: i64,
    pub sku: String,
    pub total_cents: u64,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrder {
    pub sku: String,
    pub subtotal_cents: u64,
    pub discount_percent: u8,
}

/// Repository abstraction enabling fast unit tests with fakes/spies alongside real Postgres impls.
pub trait OrderRepository: Send + Sync + 'static {
    fn insert(
        &self,
        sku: String,
        total_cents: u64,
    ) -> impl Future<Output = Result<Order, String>> + Send;
    fn find_by_id(&self, id: i64) -> impl Future<Output = Result<Option<Order>, String>> + Send;
}

/// In-memory fake + call-count spy double for deterministic isolated testing.
#[derive(Default, Clone)]
pub struct InMemoryOrderRepo {
    inner: Arc<Mutex<RepoData>>,
}

#[derive(Default)]
struct RepoData {
    next_id: i64,
    orders: Vec<Order>,
    insert_calls: usize,
}

impl InMemoryOrderRepo {
    pub fn insert_call_count(&self) -> usize {
        self.inner.lock().unwrap_or_else(|p| p.into_inner()).insert_calls
    }
}

impl OrderRepository for InMemoryOrderRepo {
    async fn insert(&self, sku: String, total_cents: u64) -> Result<Order, String> {
        let mut data = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        data.insert_calls += 1;
        data.next_id += 1;
        let order = Order {
            id: data.next_id,
            sku,
            total_cents,
        };
        data.orders.push(order.clone());
        Ok(order)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Order>, String> {
        let data = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        Ok(data.orders.iter().find(|o| o.id == id).cloned())
    }
}

/// Builds an Axum router parameterized over `OrderRepository`.
pub fn build_api<R: OrderRepository>(repo: Arc<R>) -> Router {
    Router::new()
        .route("/orders", post(create_order::<R>))
        .route("/orders/{id}", get(get_order::<R>))
        .with_state(repo)
}

async fn create_order<R: OrderRepository>(
    State(repo): State<Arc<R>>,
    Json(input): Json<CreateOrder>,
) -> Response {
    if input.sku.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "sku cannot be empty").into_response();
    }
    let total = apply_discount_cents(input.subtotal_cents, input.discount_percent);
    match repo.insert(input.sku, total).await {
        Ok(order) => (StatusCode::CREATED, Json(order)).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err).into_response(),
    }
}

async fn get_order<R: OrderRepository>(
    State(repo): State<Arc<R>>,
    Path(id): Path<i64>,
) -> Response {
    match repo.find_by_id(id).await {
        Ok(Some(order)) => (StatusCode::OK, Json(order)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "order not found").into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Macro-generated parameterized tests: each case becomes an independent `#[test]`.
    macro_rules! discount_cases {
        ($($name:ident: ($sub:expr, $pct:expr) => $expected:expr),* $(,)?) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(apply_discount_cents($sub, $pct), $expected);
                }
            )*
        };
    }

    discount_cases! {
        discount_zero: (5000, 0) => 5000,
        discount_half: (5000, 50) => 2500,
        discount_full: (5000, 100) => 0,
        discount_over_100_clamps: (5000, 200) => 0,
    }

    /// Property-based invariant check (monotonicity & bounded output without external crates).
    #[test]
    fn property_discount_never_exceeds_subtotal_and_is_monotonic() {
        for subtotal in [0_u64, 1, 99, 1_000, 123_456, 1_000_000] {
            for pct in 0..=120_u8 {
                let res = apply_discount_cents(subtotal, pct);
                assert!(res <= subtotal, "discounted {res} exceeded subtotal {subtotal}");
                if pct > 0 {
                    let prev = apply_discount_cents(subtotal, pct - 1);
                    assert!(res <= prev, "discount must be non-increasing");
                }
            }
        }
    }

    /// Deterministic snapshot test comparing serialized JSON structure against a golden snapshot.
    #[test]
    fn snapshot_order_json_contract() {
        let order = Order {
            id: 1,
            sku: "rust-book".into(),
            total_cents: 4250,
        };
        let actual = serde_json::to_string_pretty(&order).expect("serialize");
        let expected_snapshot = "{\n  \"id\": 1,\n  \"sku\": \"rust-book\",\n  \"total_cents\": 4250\n}";
        assert_eq!(actual, expected_snapshot);
    }

    #[tokio::test]
    async fn async_repo_double_tracks_insert_calls() {
        let repo = InMemoryOrderRepo::default();
        let created = repo.insert("crate-a".into(), 900).await.expect("insert");
        assert_eq!(created.id, 1);
        assert_eq!(repo.insert_call_count(), 1);
    }
}
