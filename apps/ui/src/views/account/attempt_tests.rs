use super::*;

#[test]
fn reject_short_passwords() {
    let problem = validate_password("ninechars").expect_err("The password passed.");
    assert_eq!(problem.detail, "Use at least 10 characters. It has 9.");
    assert!(validate_password("coffee beans").is_ok());
}

#[test]
fn format_email_in_use() {
    let error = ApiError::Status(EMAIL_IN_USE, "sam@example.com".to_string());
    assert_eq!(Problem::from(error).title, "This email has an account");
}

#[test]
fn find_lost_connection() {
    let lost = Problem::from(ApiError::Network("reset".to_string()));
    let refused = Problem::from(ApiError::Status(400, "Write a sentence".to_string()));
    assert!(lost.is_connection_lost && Problem::from(ApiError::Break).is_connection_lost);
    assert!(!refused.is_connection_lost);
}
