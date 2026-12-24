use serde_json::json;

use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::post_types::ClaimRequest;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;

pub async fn save_scenes(post_id: &str, scenes: &[Scene]) -> Result<PostVideo, ApiError> {
    let path = format!("/posts/{post_id}/video");
    update_json(&path, &json!({ "scenes": scenes })).await
}

pub async fn save_video_claim(
    post_id: &str,
    request: &ClaimRequest,
) -> Result<PostVideo, ApiError> {
    send_json(&format!("/posts/{post_id}/video/claims"), request).await
}
