use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::api::answer_news::AnswerNews;
use crate::api::answer_news::FoundAnswer;
use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::moved_types::build_work_path;
use crate::api::post_calls::read_post_price;
use crate::api::post_types::Post;
use crate::api::video_calls::build_file_path;
use crate::api::video_calls::load_video_state;
use crate::api::video_types::VideoFile;
use crate::api::yes_calls;
use crate::api::yes_calls::AskedPost;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LinkPosts {
    pub brand_name: Option<String>,
    pub posts: Vec<AskedPost>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostWay {
    pub code: Option<String>,
    pub brand_name: Option<String>,
}

pub fn use_post_way() -> PostWay {
    try_use_context::<PostWay>().unwrap_or_default()
}

pub async fn load_link_posts(code: String) -> Result<LinkPosts, ApiError> {
    send_json("/yes/open", &json!({ "code": code })).await
}

impl PostWay {
    pub fn is_link(&self) -> bool {
        self.code.is_some()
    }

    fn build_path(&self, (own, link): (String, String)) -> String {
        match &self.code {
            None => own,
            Some(code) => format!("/api/v1/yes/{link}?code={code}"),
        }
    }

    pub fn build_video_path(&self, id: &str) -> String {
        self.build_path((build_file_path(id), format!("video/{id}")))
    }

    pub fn build_work_path(&self, id: &str, place: usize) -> String {
        self.build_path((build_work_path(id, place), format!("files/{id}/{place}")))
    }

    pub fn list_card_paths(&self, post: &Post) -> Vec<String> {
        let cards = post.list_place_cards(None).into_iter();
        let id = &post.id;
        cards
            .map(|(place, path)| self.build_path((path, format!("cards/{id}/{place}"))))
            .collect()
    }

    pub async fn load_video(&self, id: &str) -> Result<Option<VideoFile>, ApiError> {
        match &self.code {
            None => load_video_state(id).await,
            Some(code) => send_json("/yes/video", &json!({ "code": code, "id": id })).await,
        }
    }

    async fn load_answer(&self, row: &AskedPost) -> Result<FoundAnswer, ApiError> {
        let id = &row.post.id;
        match &self.code {
            None => {
                let post = fetch_json(&format!("/posts/{id}")).await?;
                Ok(FoundAnswer::build_own(row, post))
            }
            Some(code) => send_json("/yes/post", &json!({ "code": code, "id": id })).await,
        }
    }

    pub async fn find_news(
        &self,
        old: &AskedPost,
        answer: &Result<Post, ApiError>,
    ) -> Result<Option<AnswerNews>, ApiError> {
        if !answer.as_ref().is_err_and(ApiError::is_conflict) {
            return Ok(None);
        }
        match self.load_answer(old).await {
            Err(error) if error.is_missing() => Ok(None),
            found => Ok(found?.find_news(&old.post)),
        }
    }

    pub async fn read_price(&self, id: &str) -> Result<Post, ApiError> {
        match &self.code {
            None => read_post_price(id).await,
            Some(code) => send_json("/yes/price", &json!({ "code": code, "id": id })).await,
        }
    }

    pub async fn save_yes(&self, post: &Post) -> Result<Post, ApiError> {
        let Some(code) = &self.code else {
            return yes_calls::save_yes(post).await;
        };
        let body = json!({ "code": code, "id": post.id, "key": post.yes_key });
        send_json("/yes/given", &body).await
    }

    pub async fn delete_yes(&self, id: &str) -> Result<Post, ApiError> {
        match &self.code {
            None => yes_calls::delete_yes(id).await,
            Some(code) => send_json("/yes/back", &json!({ "code": code, "id": id })).await,
        }
    }

    pub async fn save_wish(&self, post: &Post, text: &str) -> Result<Post, ApiError> {
        let Some(code) = &self.code else {
            return yes_calls::save_wish(post, text).await;
        };
        let body = json!({ "code": code, "id": post.id, "key": post.yes_key, "text": text });
        send_json("/yes/wish", &body).await
    }

    pub async fn send_note(&self, id: &str, text: &str) -> Result<(), ApiError> {
        match &self.code {
            None => send_quiet(&format!("/posts/{id}/note"), &json!({ "text": text })).await,
            Some(code) => {
                let body = json!({ "code": code, "id": id, "text": text });
                send_quiet("/yes/note", &body).await
            }
        }
    }
}

#[cfg(test)]
#[path = "post_way_tests.rs"]
mod tests;
