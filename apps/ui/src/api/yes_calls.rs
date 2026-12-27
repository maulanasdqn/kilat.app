use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::update_json;
use crate::api::client::update_quiet;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YesStep {
    Waits,
    Change,
    Given,
    #[default]
    #[serde(other)]
    Free,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YesRule {
    Team,
    Guest,
    #[default]
    #[serde(other)]
    Nobody,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct YesWish {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlanYes {
    #[serde(default)]
    pub by: Option<String>,
    pub wish: Option<YesWish>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AskedPost {
    pub post: Post,
    pub planner: Option<String>,
    #[serde(default)]
    pub maker: Option<String>,
    #[serde(default)]
    pub answer_to: Option<String>,
    #[serde(default)]
    pub is_yours: bool,
    #[serde(default)]
    pub is_own: bool,
}

impl AskedPost {
    #[must_use]
    pub fn build_with(&self, post: Post) -> Self {
        Self {
            post,
            ..self.clone()
        }
    }

    pub fn find_answer_person(&self) -> &str {
        let person = self.answer_to.as_deref().or(self.maker.as_deref());
        person.unwrap_or("the person who made it")
    }

    pub fn is_changed(&self) -> bool {
        self.planner.is_some() && self.maker != self.planner
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AskedList {
    pub posts: Vec<AskedPost>,
    pub owner: Option<String>,
    #[serde(default)]
    pub guests: Vec<String>,
    #[serde(default)]
    pub rule: YesRule,
}

impl AskedList {
    pub fn list_readers(&self) -> Vec<String> {
        let owner = self.owner.iter().filter(|_| self.rule != YesRule::Guest);
        owner.chain(&self.guests).cloned().collect()
    }

    pub fn list_own_asks(self) -> Vec<AskedPost> {
        if self.rule == YesRule::Guest {
            return Vec::new();
        }
        self.posts
    }
}

impl Post {
    pub fn is_held(&self) -> bool {
        matches!(self.yes_step, YesStep::Waits | YesStep::Change)
    }

    pub fn find_guest(&self) -> Option<&str> {
        self.plan.as_ref()?.yes.as_ref()?.by.as_deref()
    }

    pub fn find_wish(&self) -> Option<String> {
        let wish = self.plan.as_ref()?.yes.as_ref()?.wish.as_ref()?;
        (self.yes_step == YesStep::Change).then(|| wish.text.clone())
    }
}

pub async fn load_asked() -> Result<AskedList, ApiError> {
    fetch_json("/posts/yes").await
}

pub async fn save_yes(post: &Post) -> Result<Post, ApiError> {
    let body = json!({ "key": post.yes_key });
    update_json(&format!("/posts/{}/yes", post.id), &body).await
}

pub async fn delete_yes(id: &str) -> Result<Post, ApiError> {
    send_action(&format!("/posts/{id}/yes"), ApiAction::Delete).await
}

pub async fn save_wish(post: &Post, text: &str) -> Result<Post, ApiError> {
    let body = json!({ "key": post.yes_key, "text": text });
    send_json(&format!("/posts/{}/wish", post.id), &body).await
}

pub async fn save_yes_rule(rule: YesRule) -> Result<(), ApiError> {
    update_quiet("/posts/yes", &json!({ "rule": rule })).await
}

pub async fn open_held_post(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/free"), &json!({})).await
}
