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
fn validate_passes_valid_page() {
    let html = "x".repeat(2000);
    let result = build_result(200, 2000, Some(&html));
    assert!(validate(&result).is_valid);
}

#[test]
fn validate_fails_http_error() {
    let result = build_result(403, 5000, Some(&"x".repeat(5000)));
    let validation = validate(&result);
    assert!(!validation.is_valid);
    assert!(validation.reason.unwrap().contains("HTTP 403"));
}

#[test]
fn validate_fails_small_page() {
    let result = build_result(200, 100, Some("tiny"));
    assert!(!validate(&result).is_valid);
}

#[test]
fn detect_cloudflare() {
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
fn detect_captcha_with_verify() {
    let html = format!(
        "<html><body><div class='captcha'>Please verify you are human</div>{}</body></html>",
        "x".repeat(2000)
    );
    let result = build_result(200, html.len(), Some(&html));
    assert!(!validate(&result).is_valid);
}

#[test]
fn accept_recaptcha_alone() {
    let html = format!(
        "<html><body>Some page with recaptcha badge{}</body></html>",
        "x".repeat(2000)
    );
    let result = build_result(200, html.len(), Some(&html));
    assert!(validate(&result).is_valid);
}
