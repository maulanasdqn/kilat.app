use super::*;

#[test]
fn initial_is_one_large_letter() {
    assert_eq!(find_initial("owner@example.com"), "O");
    assert_eq!(find_initial(""), "K");
}
