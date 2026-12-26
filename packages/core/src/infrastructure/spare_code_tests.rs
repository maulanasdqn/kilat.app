use super::*;

#[test]
fn build_codes_to_write() {
    let codes = build_spare_codes();
    assert_eq!(codes.len(), SPARE_CODES);
    for code in &codes {
        assert_eq!(code.len(), 9);
        assert!(!code.contains(['0', '1', 'i', 'l', 'o']), "{code}");
    }
    assert_ne!(codes[0], codes[1]);
}

#[test]
fn build_hash_as_typed() {
    let person_id = Uuid::new_v4();
    let hash = build_spare_hash(person_id, "k7mp-4xwd");
    assert_eq!(build_spare_hash(person_id, " K7MP 4XWD "), hash);
    assert_ne!(build_spare_hash(person_id, "k7mp-4xwe"), hash);
    assert_ne!(build_spare_hash(Uuid::new_v4(), "k7mp-4xwd"), hash);
}
