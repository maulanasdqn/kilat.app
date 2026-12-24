use serde::Deserialize;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;
use crate::clock::load_clock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostTask {
    Send,
    Check,
    Today,
    Write,
    Plan,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WaitingPost {
    pub task: PostTask,
    pub post: Post,
}

pub async fn load_waiting() -> Result<Vec<WaitingPost>, ApiError> {
    load_clock().await;
    fetch_json("/posts/waiting").await
}
