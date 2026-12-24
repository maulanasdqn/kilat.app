use super::*;

#[test]
fn find_one_cookie() {
    let line = "theme=dark; kilat-clock=12; kilat-theme=";
    assert_eq!(find_cookie(line, "kilat-clock"), Some("12"));
    assert_eq!(find_cookie(line, "kilat-theme"), None);
    assert_eq!(find_cookie(line, "clock"), None);
}
