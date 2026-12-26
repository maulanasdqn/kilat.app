use ring::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_FIXED};
use serde_json::Value;

use super::*;

fn build_sender() -> WebPhoneSender {
    let key = build_sender_key().expect("The key was not made.");
    let sender = WebPhoneSender::build(&key, "https://kilat.app");
    sender.expect("The sender was not made.")
}

#[test]
fn build_signed_pass() {
    let sender = build_sender();
    let pass = sender.build_pass("https://web.push.apple.com/secret/path?a=1");
    let pass = pass.expect("The pass was not made.");
    let (token, key) = pass
        .strip_prefix("vapid t=")
        .and_then(|rest| rest.split_once(", k="))
        .expect("The pass has a wrong form.");
    assert_eq!(key, sender.get_public_key());
    let (text, sign) = token.rsplit_once('.').expect("The token has no sign.");
    let decode = |text: &str| URL_SAFE_NO_PAD.decode(text).expect("The text is wrong.");
    let key = UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, decode(key));
    assert!(key.verify(text.as_bytes(), &decode(sign)).is_ok());
    let body = text.split('.').nth(1).map(decode).unwrap_or_default();
    let body: Value = serde_json::from_slice(&body).expect("The body is wrong.");
    assert_eq!(body["aud"], "https://web.push.apple.com");
    assert_eq!(body["sub"], "https://kilat.app");
}

#[test]
fn accept_test_service() {
    let sender = build_sender();
    let address = "http://localhost:3907/a";
    assert!(!sender.can_reach(address));
    let sender = sender.use_test_service("http://localhost:3907/");
    assert!(sender.can_reach(address) && !sender.can_reach("http://localhost:3908/a"));
    assert!(!build_sender().use_test_service("").can_reach(address));
}
