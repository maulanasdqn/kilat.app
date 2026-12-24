use super::*;

const OLD_HASH: &str = "00112233445566778899aabbccddeeff:5386d85f2f1a29c9edf617148758ec30\
e0f45e1a4d221bda0ba016e3de32e13df34c457a0d5081e225627d142bff5b68666d4f516920eb08445517e83ee14934";

#[test]
fn match_old_password() {
    let (salt, key) = split_old_hash(OLD_HASH).expect("The old hash did not load.");
    assert!(is_old_match("Kopi \u{fb01}lter 2026", (salt, &key)));
    assert!(is_old_match("Kopi filter 2026", (salt, &key)));
    assert!(!is_old_match("Kopi filter 2025", (salt, &key)));
}

#[test]
fn reject_other_hashes() {
    assert!(split_old_hash("").is_none());
    assert!(split_old_hash("$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA").is_none());
    assert!(split_old_hash("0011:zz").is_none());
    assert!(split_old_hash(&OLD_HASH[..80]).is_none());
}
