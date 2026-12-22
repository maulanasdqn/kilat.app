use super::browser_types::BrowserScrapeResponse;
use crate::domain::entity::WorkflowStep;

#[test]
fn reads_http_status_from_cosmium() {
    let body = r#"{"url":"https://example.com","final_url":"https://example.com/","http_status":200,"html_length":5,"user_agent":"ua","cookies_count":0,"blocked":false,"extracted":{},"elapsed_ms":10,"attempts":1}"#;
    let response: BrowserScrapeResponse = serde_json::from_str(body)
        .expect("Cosmium response body did not parse. Check the BrowserScrapeResponse fields.");
    assert_eq!(response.status, 200);
    assert_eq!(response.attempts, 1);
}

#[test]
fn leaves_out_empty_extract_limit() {
    let step = WorkflowStep::Extract {
        name: "items".into(),
        selector: ".item".into(),
        limit: None,
    };
    let text = serde_json::to_string(&step)
        .expect("Workflow step did not serialize. Check the WorkflowStep serde attributes.");
    assert!(!text.contains("limit"), "{text}");
}

#[test]
fn gives_script_a_default_name() {
    let step: WorkflowStep = serde_json::from_str(r#"{"type":"script","code":"return 1"}"#)
        .expect("Script step did not parse. Check the WorkflowStep::Script fields.");
    let text = serde_json::to_string(&step)
        .expect("Workflow step did not serialize. Check the WorkflowStep serde attributes.");
    assert!(text.contains(r#""name":"script""#), "{text}");
}
