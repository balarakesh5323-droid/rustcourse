use std::error::Error as StdError;
use std::fmt;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use thiserror::Error;

/// Domain-level error: pure business rule failures, independent of HTTP or SQL crates.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("validation failed on '{field}': {reason}")]
    Validation { field: &'static str, reason: String },

    #[error("resource '{entity}' with id '{id}' was not found")]
    NotFound { entity: &'static str, id: String },

    #[error("conflict: {0}")]
    Conflict(String),
}

/// Low-level infrastructure failure simulating a database/IO driver error.
#[derive(Debug, Error)]
#[error("storage I/O failure on operation '{op}': {detail}")]
pub struct StorageFailure {
    pub op: &'static str,
    pub detail: String,
}

/// Contextual wrapper preserving `#[source]` chain for operational debugging (`anyhow`-style).
#[derive(Debug)]
pub struct ContextError {
    context: String,
    source: Box<dyn StdError + Send + Sync>,
}

impl fmt::Display for ContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.context, self.source)
    }
}

impl StdError for ContextError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(self.source.as_ref())
    }
}

pub trait ContextExt<T> {
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, ContextError>;
}

impl<T, E: StdError + Send + Sync + 'static> ContextExt<T> for Result<T, E> {
    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, ContextError> {
        self.map_err(|err| ContextError {
            context: f(),
            source: Box::new(err),
        })
    }
}

/// Application boundary error translating domain + infra errors into safe HTTP responses.
#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),

    #[error("internal failure")]
    Internal(#[from] ContextError),
}

#[derive(Serialize)]
struct PublicErrorBody {
    error: String,
    code: &'static str,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, public_message) = match &self {
            AppError::Domain(DomainError::Validation { .. }) => {
                (StatusCode::BAD_REQUEST, "VALIDATION_ERROR", self.to_string())
            }
            AppError::Domain(DomainError::NotFound { .. }) => {
                (StatusCode::NOT_FOUND, "NOT_FOUND", self.to_string())
            }
            AppError::Domain(DomainError::Conflict(_)) => {
                (StatusCode::CONFLICT, "CONFLICT", self.to_string())
            }
            AppError::Internal(ctx) => {
                // Log the full internal error chain server-side; NEVER expose internal details to clients.
                eprintln!("[internal error] {}", format_error_chain(ctx));
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR",
                    "an unexpected internal error occurred".to_string(),
                )
            }
        };

        (
            status,
            Json(PublicErrorBody {
                error: public_message,
                code,
            }),
        )
            .into_response()
    }
}

/// Walks the full `Error::source()` chain for structured server logs.
pub fn format_error_chain(err: &dyn StdError) -> String {
    let mut parts = vec![err.to_string()];
    let mut current = err.source();
    while let Some(cause) = current {
        parts.push(cause.to_string());
        current = cause.source();
    }
    parts.join(" -> caused by: ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body;

    #[test]
    fn domain_errors_map_to_expected_http_statuses() {
        let err = AppError::from(DomainError::NotFound {
            entity: "user",
            id: "42".into(),
        });
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn internal_errors_walk_source_chain_and_redact_http_body() {
        let raw_io: Result<(), StorageFailure> = Err(StorageFailure {
            op: "insert_user",
            detail: "postgres password auth failed for db_admin".into(),
        });
        let wrapped = raw_io.with_context(|| "creating user account".to_string());
        let ctx = wrapped.expect_err("err");
        let chain = format_error_chain(&ctx);
        assert!(chain.contains("creating user account"));
        assert!(chain.contains("storage I/O failure"));

        let resp = AppError::from(ctx).into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let bytes = body::to_bytes(resp.into_body(), 1024).await.expect("body");
        let body_text = String::from_utf8_lossy(&bytes);
        assert!(!body_text.contains("db_admin"), "secret leaked in 500 body!");
        assert!(body_text.contains("an unexpected internal error occurred"));
    }
}
