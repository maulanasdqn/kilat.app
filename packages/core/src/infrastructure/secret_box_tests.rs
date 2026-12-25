use super::*;

fn build_box(letter: u8) -> SecretBox {
    let key = STANDARD.encode([letter; KEY_BYTES]);
    SecretBox::new(&key).expect("The key has the correct size.")
}

#[test]
fn open_own_secret() {
    let vault = build_box(1);
    let first = vault
        .close("abcd efgh", "one")
        .expect("The box closes the text.");
    let second = vault
        .close("abcd efgh", "one")
        .expect("The box closes the text.");
    assert_ne!(first, second);
    assert!(!first.contains("abcd"));
    let text = vault.open(&first, "one").expect("The box opens the text.");
    assert_eq!(text, "abcd efgh");
}

#[test]
fn reject_other_owner() {
    let vault = build_box(1);
    let secret = vault
        .close("abcd", "one")
        .expect("The box closes the text.");
    assert!(vault.open(&secret, "two").is_err());
    assert!(build_box(2).open(&secret, "one").is_err());
    assert!(vault.open("x", "one").is_err());
}

#[test]
fn reject_short_key() {
    for key in ["", "abc", "c2hvcnQ="] {
        assert!(SecretBox::new(key).is_err());
    }
}
