use serde::{Deserialize, Serialize};

use super::proxy_label::build_proxy_label;
use crate::domain::entity::{ScrapeJobResult, WorkflowStep};

#[derive(Serialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct BrowserScrapeRequest<'a> {
    pub url: &'a str,
    pub profile: &'a str,
    pub screenshot: bool,
    pub headful: bool,
    pub wait_ms: u32,
    pub extract: &'a [String],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: &'a Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_for_api: Option<&'a str>,
    #[serde(skip_serializing_if = "<[WorkflowStep]>::is_empty")]
    pub workflow: &'a [WorkflowStep],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<&'a str>,
    pub include_html: bool,
    pub retries: u32,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub geo_sync: bool,
}

#[derive(Deserialize)]
pub struct BrowserScrapeResponse {
    pub final_url: String,
    #[serde(default, alias = "http_status")]
    pub status: i32,
    #[serde(default)]
    pub html_length: usize,
    pub html: Option<String>,
    #[serde(default)]
    pub extracted: serde_json::Value,
    pub screenshot_base64: Option<String>,
    #[serde(default)]
    pub blocked: bool,
    pub proxy_used: Option<String>,
    #[serde(default)]
    pub profile_used: String,
    #[serde(default)]
    pub elapsed_ms: u64,
    #[serde(default)]
    pub attempts: i32,
}

impl From<BrowserScrapeResponse> for ScrapeJobResult {
    fn from(result: BrowserScrapeResponse) -> Self {
        Self {
            final_url: result.final_url,
            http_status: result.status,
            html_length: result.html_length,
            html: result.html,
            extracted: result.extracted,
            screenshot_base64: result.screenshot_base64,
            blocked: result.blocked,
            proxy_used: result.proxy_used.as_deref().map(build_proxy_label),
            profile_used: result.profile_used,
            elapsed_ms: result.elapsed_ms,
            attempts: result.attempts,
        }
    }
}
