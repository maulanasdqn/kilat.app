use serde::Deserialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordLine {
    FirstLine,
    Text,
    LastLine,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct LeftWords {
    pub words: Vec<String>,
    #[serde(default)]
    pub lines: Vec<WordLine>,
    #[serde(default)]
    pub pictures: Vec<LeftPicture>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LeftPicture {
    pub place: usize,
    pub words: Vec<String>,
}

pub async fn load_left_words(id: &str) -> Result<LeftWords, ApiError> {
    fetch_json(&format!("/posts/{id}/left-words")).await
}

pub async fn accept_left_words(id: &str, words: &[String]) -> Result<Post, ApiError> {
    let body = json!({ "words": words });
    send_json(&format!("/posts/{id}/left-words"), &body).await
}
