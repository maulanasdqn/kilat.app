use super::*;

#[test]
fn find_end_of_link() {
    let link = SentLink {
        old: "old@example.com".to_string(),
        new: "new@example.com".to_string(),
        sent_at: 1_000,
    };
    assert!(is_open(
        &link,
        ("old@example.com", 1_000 + LINK_SECONDS - 1)
    ));
    assert!(!is_open(&link, ("old@example.com", 1_000 + LINK_SECONDS)));
    assert!(!is_open(&link, ("new@example.com", 1_001)));
}
