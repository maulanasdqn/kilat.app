use super::*;

const ENCODED_LENGTH: usize = 43;

#[test]
fn builds_a_new_token_each_time() {
    let first = build_secret_token();
    assert_eq!(first.len(), ENCODED_LENGTH);
    assert_ne!(first, build_secret_token());
}

#[test]
fn builds_one_hash_for_one_token() {
    let token = build_secret_token();
    assert_eq!(build_token_hash(&token), build_token_hash(&token));
    assert_ne!(build_token_hash(&token), token);
}
