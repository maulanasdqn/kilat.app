use super::*;
use crate::domain::entity::ScrapeJobResult;

fn build_result(status: i32, html_length: usize, html: Option<&str>) -> ScrapeJobResult {
    ScrapeJobResult {
        final_url: "https://example.com".into(),
        http_status: status,
        html_length,
        html: html.map(String::from),
        extracted: serde_json::Value::Null,
        screenshot_base64: None,
        blocked: false,
        proxy_used: None,
        profile_used: "default".into(),
        elapsed_ms: 100,
        attempts: 1,
    }
}

#[test]
fn valid_page_passes() {
    let html = "x".repeat(2000);
    let result = build_result(200, 2000, Some(&html));
    assert!(validate(&result).is_valid);
}

#[test]
fn http_error_fails() {
    let result = build_result(403, 5000, Some(&"x".repeat(5000)));
    let validation = validate(&result);
    assert!(!validation.is_valid);
    assert!(validation.reason.unwrap().contains("HTTP 403"));
}

#[test]
fn small_page_fails() {
    let result = build_result(200, 100, Some("tiny"));
    assert!(!validate(&result).is_valid);
}

#[test]
fn cloudflare_detected() {
    let html = format!(
        "<html><head><title>Just a moment...</title></head><body>{}</body></html>",
        "x".repeat(2000)
    );
    let result = build_result(200, html.len(), Some(&html));
    let validation = validate(&result);
    assert!(!validation.is_valid);
    assert!(validation.reason.unwrap().contains("cloudflare"));
}

#[test]
fn captcha_with_verify_detected() {
    let html = format!(
        "<html><body><div class='captcha'>Please verify you are human</div>{}</body></html>",
        "x".repeat(2000)
    );
    let result = build_result(200, html.len(), Some(&html));
    assert!(!validate(&result).is_valid);
}

#[test]
fn recaptcha_alone_not_flagged() {
    let html = format!(
        "<html><body>Some page with recaptcha badge{}</body></html>",
        "x".repeat(2000)
    );
    let result = build_result(200, html.len(), Some(&html));
    assert!(validate(&result).is_valid);
}
