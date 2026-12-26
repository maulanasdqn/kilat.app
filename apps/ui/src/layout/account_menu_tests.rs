use super::*;

#[test]
fn build_initial_large_letter() {
    assert_eq!(find_initial("owner@example.com"), "O");
    assert_eq!(find_initial(""), "K");
}

#[test]
fn format_label_with_brand() {
    let email = "owner@example.com";
    let label = format_account_label(Some("Northbeam"), email);
    assert_eq!(label, "Northbeam. Your account, owner@example.com");
    let label = format_account_label(None, email);
    assert_eq!(label, "Your account, owner@example.com");
}
