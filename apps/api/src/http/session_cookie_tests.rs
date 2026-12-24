use super::*;

fn build_headers(cookie: &str) -> HeaderMap {
    let mut headers = HeaderMap::new();
    let line = cookie.parse().expect("The cookie line is not valid.");
    headers.insert(COOKIE, line);
    headers
}

#[test]
fn finds_the_session_among_cookies() {
    let headers = build_headers("theme=dark; kilat_session=abc; other=1");
    assert_eq!(find_session_token(&headers).as_deref(), Some("abc"));
}

#[test]
fn finds_no_session_in_other_cookies() {
    assert_eq!(
        find_session_token(&build_headers("xkilat_session=abc")),
        None
    );
    assert_eq!(find_session_token(&build_headers("kilat_session=")), None);
    assert_eq!(find_session_token(&HeaderMap::new()), None);
}

#[test]
fn builds_a_cookie_scripts_cannot_read() {
    let cookie = build_session_cookie("abc");
    assert!(cookie.starts_with("kilat_session=abc; "));
    for rule in ["HttpOnly", "Secure", "SameSite=Strict", "Max-Age=2592000"] {
        assert!(cookie.contains(rule));
    }
    assert!(build_empty_cookie().contains("Max-Age=0"));
}
