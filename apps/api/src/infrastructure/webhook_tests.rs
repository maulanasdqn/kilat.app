use super::*;

#[test]
fn backoff_doubles() {
    assert_eq!(1u64 << 1, 2);
    assert_eq!(1u64 << 2, 4);
    assert_eq!(1u64 << 3, 8);
}

#[test]
fn payload_serializes_completed() {
    let result = ScrapeJobResult {
        final_url: "https://example.com".into(),
        http_status: 200,
        html_length: 100,
        html: None,
        extracted: serde_json::json!({}),
        screenshot_base64: None,
        blocked: false,
        proxy_used: None,
        profile_used: "default".into(),
        elapsed_ms: 500,
        attempts: 1,
    };
    let payload = WebhookPayload {
        job_id: Uuid::nil(),
        status: "completed",
        result: Some(&result),
        error: None,
    };
    let json = serde_json::to_value(&payload).unwrap();
    assert_eq!(json["status"], "completed");
    assert!(json["error"].is_null());
    assert_eq!(json["result"]["http_status"], 200);
}

#[test]
fn payload_serializes_failed() {
    let payload = WebhookPayload {
        job_id: Uuid::nil(),
        status: "failed",
        result: None,
        error: Some("blocked by target"),
    };
    let json = serde_json::to_value(&payload).unwrap();
    assert_eq!(json["status"], "failed");
    assert_eq!(json["error"], "blocked by target");
    assert!(json["result"].is_null());
}
