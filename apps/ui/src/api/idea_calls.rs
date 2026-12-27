use serde_json::json;
use serde_json::Value;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::update_quiet;
use crate::api::client::ApiError;
use crate::api::idea_types::BatchIdea;
use crate::api::idea_types::IdeaPage;
use crate::api::idea_types::PostBatch;
use crate::api::plan_calls::load_zone_value;

pub const IDEAS_PATH: &str = "/plan/ideas";

pub async fn load_ideas() -> Result<IdeaPage, ApiError> {
    fetch_json(IDEAS_PATH).await
}

pub async fn hide_idea(key: &str) -> Result<(), ApiError> {
    delete_quiet(&format!("/plan/ideas/{key}")).await
}

pub async fn restore_idea(key: &str) -> Result<(), ApiError> {
    update_quiet(&format!("/plan/ideas/{key}"), &Value::Null).await
}

pub async fn start_batch(ideas: &[BatchIdea]) -> Result<(), ApiError> {
    send_quiet("/plan/writing", &json!({ "ideas": ideas })).await
}

pub async fn load_batch() -> Result<Option<PostBatch>, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/plan/writing?time_zone={zone}")).await
}

pub async fn save_batch_seen() -> Result<(), ApiError> {
    send_quiet("/plan/writing/seen", &Value::Null).await
}

pub async fn start_waiting() -> Result<(), ApiError> {
    send_quiet("/plan/writing/waiting", &Value::Null).await
}

pub async fn start_row(place: usize) -> Result<(), ApiError> {
    send_quiet(&format!("/plan/writing/{place}"), &Value::Null).await
}
