use super::*;

fn build_credentials(email: &str, password: &str) -> Credentials {
    Credentials {
        email: email.to_string(),
        password: password.to_string(),
    }
}

#[test]
fn validates_a_good_account() {
    let checked = validate_credentials(&build_credentials(" Sam@Example.com ", "coffee beans"))
        .expect("The account is not valid.");
    assert_eq!(checked.email, "sam@example.com");
    assert_eq!(checked.password, "coffee beans");
}

#[test]
fn rejects_short_passwords() {
    let found = validate_credentials(&build_credentials("sam@example.com", "ninechars"));
    assert!(matches!(found, Err(DomainError::InvalidInput(_))));
}

#[test]
fn rejects_long_passwords() {
    let password = "a".repeat(MAX_PASSWORD_LENGTH + 1);
    assert!(validate_password(&password).is_err());
}

#[test]
fn rejects_bad_emails() {
    assert!(validate_credentials(&build_credentials("sam", "coffee beans")).is_err());
}

#[test]
fn skips_the_password_hash() {
    let person = Person {
        id: Uuid::new_v4(),
        email: "sam@example.com".to_string(),
        password_hash: "secret".to_string(),
        confirmed_at: None,
        created_at: Utc::now(),
    };
    let text = serde_json::to_string(&person).expect("The person did not serialize.");
    assert!(!text.contains("secret"));
}
