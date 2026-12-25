use serde::Deserialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostPicture {
    pub image_key: String,
    pub image_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct PictureChoice {
    pub own: Vec<PostPicture>,
    pub shop: Vec<PostPicture>,
}

pub async fn load_pictures(id: &str) -> Result<PictureChoice, ApiError> {
    fetch_json(&format!("/posts/{id}/pictures")).await
}

pub async fn save_picture(id: &str, image_key: &str) -> Result<Post, ApiError> {
    let body = json!({ "image_key": image_key });
    update_json(&format!("/posts/{id}/picture"), &body).await
}
