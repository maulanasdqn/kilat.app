use serde::Deserialize;
use serde::Serialize;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticlePart {
    pub heading: String,
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ArticleWords {
    pub title: String,
    pub parts: Vec<ArticlePart>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ArticleView {
    pub parts: Vec<ArticlePart>,
    pub minutes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostProof {
    pub sentence: String,
    pub link: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ArticleState {
    #[serde(default, rename = "article_view")]
    pub view: Option<ArticleView>,
    #[serde(default)]
    pub proofs: Vec<PostProof>,
    #[serde(default)]
    pub idea: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default)]
    pub copy_of: Option<String>,
}

impl Post {
    pub fn is_article(&self) -> bool {
        self.article.view.is_some()
    }

    pub fn get_noun(&self) -> &'static str {
        if self.is_article() {
            "article"
        } else {
            "post"
        }
    }

    pub fn build_article_words(&self) -> ArticleWords {
        let view = self.article.view.clone().unwrap_or_default();
        ArticleWords {
            title: self.words.first_line.clone(),
            parts: view.parts,
        }
    }
}

pub async fn find_article_copy(id: &str) -> Result<Option<Post>, ApiError> {
    fetch_json(&format!("/posts/{id}/article/copy")).await
}

pub async fn create_article_copy(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/article/copy"), &serde_json::json!({})).await
}

pub async fn save_article(id: &str, words: &ArticleWords) -> Result<Post, ApiError> {
    update_json(&format!("/posts/{id}/article"), words).await
}
