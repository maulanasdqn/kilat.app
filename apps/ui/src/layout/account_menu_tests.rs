use super::*;

#[test]
fn build_initial_large_letter() {
    assert_eq!(find_initial("owner@example.com"), "O");
    assert_eq!(find_initial(""), "K");
}
