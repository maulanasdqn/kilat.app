use super::*;

const ENCODED_LENGTH: usize = 43;

#[test]
fn build_new_token_always() {
    let first = build_secret_token();
    assert_eq!(first.len(), ENCODED_LENGTH);
    assert_ne!(first, build_secret_token());
}

#[test]
fn build_same_token_hash() {
    let token = build_secret_token();
    assert_eq!(build_token_hash(&token), build_token_hash(&token));
    assert_ne!(build_token_hash(&token), token);
}
