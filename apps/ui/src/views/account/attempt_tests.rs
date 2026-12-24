use super::*;

#[test]
fn reject_short_passwords() {
    let problem = validate_password("ninechars").expect_err("The password passed.");
    assert_eq!(problem.detail, "Use at least 10 characters. It has 9.");
    assert!(validate_password("coffee beans").is_ok());
}

#[test]
fn format_conflict() {
    let build = |text: &str| Problem::from(ApiError::Status(CONFLICT, text.to_string()));
    let email = build("This email has an account. Log in with it, or use a different email.");
    assert_eq!(email.title, "This email has an account");
    assert_eq!(email.detail, "Log in with it, or use a different email.");
    let post = build("This post changed after you opened it. Read the new words first.");
    assert_eq!(post.title, "This post changed after you opened it");
}

#[test]
fn find_lost_connection() {
    let lost = Problem::from(ApiError::Network("reset".to_string()));
    let refused = Problem::from(ApiError::Status(400, "Write a sentence".to_string()));
    assert!(lost.is_connection_lost && Problem::from(ApiError::Break).is_connection_lost);
    assert!(!refused.is_connection_lost);
}
