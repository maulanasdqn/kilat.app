use super::*;

#[test]
fn rejects_short_passwords() {
    let problem = validate_password("ninechars").expect_err("The password passed.");
    assert_eq!(
        problem.detail,
        "Use at least 10 characters. It has 9."
    );
    assert!(validate_password("coffee beans").is_ok());
}

#[test]
fn explains_an_email_in_use() {
    let error = ApiError::Status(EMAIL_IN_USE, "sam@example.com".to_string());
    assert_eq!(Problem::from(error).title, "This email has an account");
}
