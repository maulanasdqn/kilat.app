use std::fmt::Write;

use ring::signature::{Ed25519KeyPair, KeyPair};

use super::*;

fn write_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

#[test]
fn match_signed_body() {
    let pair = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).expect("The seed is bad.");
    let key = SignatureKey::parse(&write_hex(pair.public_key().as_ref()));
    let key = key.expect("The key is bad.");
    let signature = write_hex(pair.sign(b"100{}").as_ref());
    assert!(key.is_match(&signature, ("100", b"{}")));
    assert!(!key.is_match(&signature, ("101", b"{}")));
    assert!(!key.is_match(&signature, ("100", b"{ }")));
    assert!(!key.is_match("", ("100", b"{}")));
    assert!(!key.is_match("zz", ("100", b"{}")));
}

#[test]
fn stop_bad_keys() {
    let bad = ["", "ab", "+1", "é0", &"z".repeat(64)];
    assert!(bad.iter().all(|key| SignatureKey::parse(key).is_none()));
}
