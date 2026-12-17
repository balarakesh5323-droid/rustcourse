use error_handling_architecture::{AppError, ContextExt, DomainError, StorageFailure, format_error_chain};

fn main() {
    println!("== Lesson 39: Error Handling Architecture ==");

    let domain_err = AppError::from(DomainError::Validation {
        field: "email",
        reason: "must contain '@'".into(),
    });
    println!("Domain error: {domain_err}");

    let io_err: Result<(), StorageFailure> = Err(StorageFailure {
        op: "connect",
        detail: "connection refused on 127.0.0.1:5432".into(),
    });
    let wrapped = io_err.with_context(|| "bootstrapping repository".into()).unwrap_err();
    println!("Full server error chain: {}", format_error_chain(&wrapped));
}
