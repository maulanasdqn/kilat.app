use super::*;

const WEBKIT: &str = "AppleWebKit/537.36 (KHTML, like Gecko)";

#[test]
fn format_names_of_browsers() {
    for (browser, name) in [
        (format!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) {WEBKIT} Chrome/143.0 Safari/537.36"), "Windows, Chrome"),
        (format!("Mozilla/5.0 (Windows NT 10.0) {WEBKIT} Chrome/143.0 Safari/537.36 Edg/143.0"), "Windows, Edge"),
        (format!("Mozilla/5.0 (Linux; Android 10; K) {WEBKIT} Chrome/143.0 Mobile Safari/537.36"), "Android, Chrome"),
        (format!("Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) {WEBKIT} Version/26.0 Mobile/15E148 Safari/604.1"), "iPhone, Safari"),
        (format!("Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) {WEBKIT} CriOS/143.0 Mobile Safari/604.1"), "iPhone, Chrome"),
        (format!("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) {WEBKIT} Version/26.0 Safari/605.1.15"), "Mac, Safari"),
        ("Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0".to_string(), "Linux, Firefox"),
        (format!("Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) {WEBKIT} Mobile/15E148"), "iPhone"),
    ] {
        assert_eq!(format_device_name(&browser).as_deref(), Some(name));
    }
}

#[test]
fn hide_name_of_program() {
    assert_eq!(format_device_name("curl/8.5.0"), None);
    assert_eq!(format_device_name(""), None);
}
