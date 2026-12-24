use super::is_constant_time_equal;

#[test]
fn accept_same_strings() {
    assert!(is_constant_time_equal(b"hello", b"hello"));
}

#[test]
fn reject_different_strings() {
    assert!(!is_constant_time_equal(b"hello", b"world"));
}

#[test]
fn reject_different_lengths() {
    assert!(!is_constant_time_equal(b"hi", b"hello"));
}

#[test]
fn accept_empty_strings() {
    assert!(is_constant_time_equal(b"", b""));
}

#[test]
fn reject_one_changed_byte() {
    assert!(!is_constant_time_equal(b"abc", b"abd"));
}
