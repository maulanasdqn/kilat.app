use super::constant_time_eq;

#[test]
fn same_strings() {
    assert!(constant_time_eq(b"hello", b"hello"));
}

#[test]
fn different_strings() {
    assert!(!constant_time_eq(b"hello", b"world"));
}

#[test]
fn different_lengths() {
    assert!(!constant_time_eq(b"hi", b"hello"));
}

#[test]
fn empty_strings() {
    assert!(constant_time_eq(b"", b""));
}

#[test]
fn one_byte_diff() {
    assert!(!constant_time_eq(b"abc", b"abd"));
}
