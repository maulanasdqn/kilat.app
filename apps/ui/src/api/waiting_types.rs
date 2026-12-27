use serde::Deserialize;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::plan_calls::load_zone_value;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostTask {
    SoldOut,
    Back,
    Stopped,
    Send,
    Check,
    Today,
    Yes,
    Change,
    Missed,
    Write,
    Plan,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WaitingPost {
    pub task: PostTask,
    pub name: String,
    pub post: Post,
}

pub async fn load_waiting() -> Result<Vec<WaitingPost>, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/posts/waiting?time_zone={zone}")).await
}
