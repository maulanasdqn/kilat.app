use super::*;

#[test]
fn hide_text_of_proxy() {
    for body in [
        "<html>502 Bad Gateway</html>",
        "bad connect ECONNREFUSED",
        "",
    ] {
        let error = build_status_error(502, body);
        assert_eq!(error.find_loss(), Some(Loss::Server), "{body}");
        assert!(error.to_string().starts_with("kilat has a short break"));
    }
    let other = build_status_error(413, "<html>Too large</html>");
    assert_eq!(other.to_string(), PLAIN_REASON);
    assert_eq!(other.find_loss(), None);
}

#[test]
fn show_reason_of_api() {
    let error = build_status_error(500, r#"{"error":"The disk is full."}"#);
    assert_eq!(error.to_string(), "The disk is full.");
    assert_eq!(error.find_loss(), None);
    assert!(build_status_error(401, r#"{"error":"unauthorized"}"#).is_signed_out());
}

#[test]
fn find_fault_of_server() {
    let error = build_status_error(500, r#"{"error":"This did not work."}"#);
    assert!(error.is_server_fault());
    assert!(ApiError::Decode(String::new()).is_server_fault());
    assert!(!build_status_error(404, r#"{"error":"No post."}"#).is_server_fault());
    assert!(!build_status_error(502, "").is_server_fault());
}
