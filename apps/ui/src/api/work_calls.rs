use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;

pub const WORK_FILE: &str = "/api/v1/account/work/file";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkCount {
    pub posts: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkSize {
    pub posts: i64,
    pub pictures: i64,
    pub videos: i64,
    pub carousels: i64,
    pub bytes: i64,
    pub can_mail: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HelpRequest {
    pub text: String,
    pub post_id: Option<String>,
    pub page: Option<String>,
}

pub async fn load_work_count() -> Result<WorkCount, ApiError> {
    fetch_json("/account/work").await
}

pub async fn load_work_size() -> Result<WorkSize, ApiError> {
    fetch_json("/account/work/size").await
}

pub async fn send_work_link() -> Result<(), ApiError> {
    send_quiet("/account/work/mail", &json!({})).await
}

pub async fn send_help(request: &HelpRequest) -> Result<(), ApiError> {
    send_quiet("/account/help", request).await
}
