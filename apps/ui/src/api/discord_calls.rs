use serde::Deserialize;
use serde_json::json;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;

const PATH: &str = "/discord";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DiscordView {
    pub is_open: bool,
    pub is_connected: bool,
    pub kept_days: i64,
    pub requests: Vec<DiscordRequest>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct DiscordRequest {
    pub id: String,
    pub text: String,
    pub link: String,
    pub server: Option<String>,
    pub channel: Option<String>,
    pub written_at: String,
    pub minutes_ago: i64,
    pub answered_at: Option<String>,
}

#[derive(Deserialize)]
struct DiscordPage {
    page: String,
}

#[derive(Deserialize)]
struct DiscordPlace {
    project_id: String,
}

pub async fn load_discord() -> Result<DiscordView, ApiError> {
    fetch_json(PATH).await
}

pub async fn start_discord(project_id: &str) -> Result<String, ApiError> {
    let body = json!({ "project_id": project_id });
    let answer: DiscordPage = send_json(&format!("{PATH}/start"), &body).await?;
    Ok(answer.page)
}

pub async fn connect_discord(key: &str, code: &str) -> Result<String, ApiError> {
    let body = json!({ "key": key, "code": code });
    let answer: DiscordPlace = send_json(&format!("{PATH}/finish"), &body).await?;
    Ok(answer.project_id)
}

pub async fn delete_discord() -> Result<(), ApiError> {
    delete_quiet(PATH).await
}

pub async fn set_answered(id: &str) -> Result<(), ApiError> {
    send_quiet(&format!("{PATH}/requests/{id}/answered"), &()).await
}

pub async fn remove_request(id: &str) -> Result<(), ApiError> {
    send_quiet(&format!("{PATH}/requests/{id}/removed"), &()).await
}

pub async fn restore_request(id: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("{PATH}/requests/{id}/removed")).await
}
