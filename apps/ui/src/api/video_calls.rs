use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::update_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::post_types::ClaimRequest;
use crate::api::scene_look::SceneLook;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::api::video_types::VideoFile;
use crate::api::video_types::VideoNews;

pub fn build_file_path(post_id: &str) -> String {
    format!("/api/v1/posts/{post_id}/video/file")
}

pub async fn save_scenes(
    post_id: &str,
    scenes: &[Scene],
    known_at: &str,
) -> Result<PostVideo, ApiError> {
    let path = format!("/posts/{post_id}/video");
    update_json(&path, &json!({ "scenes": scenes, "known_at": known_at })).await
}

pub async fn build_scene_looks(
    post_id: &str,
    scenes: &[Scene],
) -> Result<Vec<SceneLook>, ApiError> {
    let path = format!("/posts/{post_id}/video/looks");
    send_json(&path, &json!({ "scenes": scenes })).await
}

pub async fn save_video_claim(
    post_id: &str,
    request: &ClaimRequest,
) -> Result<PostVideo, ApiError> {
    send_json(&format!("/posts/{post_id}/video/claims"), request).await
}

pub async fn load_post_words(post_id: &str) -> Result<PostVideo, ApiError> {
    send_action(&format!("/posts/{post_id}/video/words"), ApiAction::Post).await
}

pub async fn save_own_words(post_id: &str) -> Result<PostVideo, ApiError> {
    update_json(&format!("/posts/{post_id}/video/words"), &json!({})).await
}

pub async fn start_video_file(post_id: &str) -> Result<PostVideo, ApiError> {
    send_action(&format!("/posts/{post_id}/video/file"), ApiAction::Post).await
}

pub async fn load_video_state(post_id: &str) -> Result<Option<VideoFile>, ApiError> {
    fetch_json(&format!("/posts/{post_id}/video/state")).await
}

pub async fn save_video_seen(post_id: &str) -> Result<(), ApiError> {
    send_quiet(&format!("/posts/{post_id}/video/seen"), &json!({})).await
}

pub async fn load_video_news() -> Result<Vec<VideoNews>, ApiError> {
    fetch_json("/posts/videos").await
}
