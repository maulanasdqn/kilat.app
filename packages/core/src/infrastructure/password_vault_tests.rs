use super::*;

#[tokio::test]
async fn finds_the_right_password() {
    let vault = PasswordVault::build().expect("The vault did not build.");
    let hash = vault
        .build_password_hash("coffee beans")
        .await
        .expect("The hash failed.");
    assert!(hash.starts_with("$argon2id$"));
    let is_right = vault.is_password_match("coffee beans", Some(&hash)).await;
    assert!(is_right.expect("The check failed."));
    let is_wrong = vault.is_password_match("coffee bean", Some(&hash)).await;
    assert!(!is_wrong.expect("The check failed."));
}

#[tokio::test]
async fn rejects_an_unknown_account() {
    let vault = PasswordVault::build().expect("The vault did not build.");
    let is_same = vault.is_password_match(EMPTY_ACCOUNT_PASSWORD, None).await;
    assert!(!is_same.expect("The check failed."));
}
