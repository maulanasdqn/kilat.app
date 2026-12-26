use serde_json::json;

use super::*;
use crate::http::account_requests::EmailRequest;

#[test]
fn format_one_issue_line() {
    let text = format_issues("\n  - email: Invalid email");
    assert_eq!(
        text,
        "The request body is not valid: email: Invalid email. Correct it and send it again."
    );
}

#[test]
fn join_many_issue_lines() {
    let text = format_issues("\n  - a: Too short\n  - b: Required");
    assert!(text.contains("a: Too short; b: Required"));
}

#[test]
fn read_body_that_fits() {
    let body: EmailRequest = read_valid_body(json!({ "email": "a@kilat.app" })).unwrap();
    assert_eq!(body.email, "a@kilat.app");
}

#[test]
fn reject_empty_email() {
    let result = read_valid_body::<EmailRequest>(json!({ "email": "" }));
    let Err(DomainError::InvalidInput(message)) = result else {
        panic!("An empty email must give InvalidInput");
    };
    assert!(message.starts_with("The request body is not valid"));
    assert!(message.contains("email"));
}

#[test]
fn reject_missing_field() {
    let result = read_valid_body::<EmailRequest>(json!({}));
    assert!(matches!(result, Err(DomainError::InvalidInput(_))));
}
