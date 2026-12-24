use super::has_login_cookie;

#[test]
fn find_login_cookies() {
    assert!(!has_login_cookie(""));
    assert!(!has_login_cookie("theme=dark; other=kilat-login"));
    assert!(!has_login_cookie("kilat_session="));
    assert!(has_login_cookie("theme=dark; kilat_session=abc"));
    assert!(has_login_cookie("kilat-login=yes"));
}
