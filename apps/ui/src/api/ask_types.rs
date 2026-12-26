use serde::Deserialize;
use serde::Serialize;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::post_types::PostRequest;

const ASK_PATH: &str = "/credits/ask";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AskWay {
    Email,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskSide {
    You,
    Team,
}

#[derive(Serialize)]
struct AskRequest<'a> {
    way: AskWay,
    posts: usize,
    #[serde(flatten)]
    request: &'a PostRequest,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AskView {
    pub owner_email: Option<String>,
    pub can_email: bool,
    pub can_answer: bool,
    pub asked_by: Option<AskSide>,
    pub emailed_at: Option<String>,
    pub plans_link: String,
}

pub async fn load_ask() -> Result<AskView, ApiError> {
    fetch_json(ASK_PATH).await
}

pub async fn send_ask(
    (way, posts): (AskWay, usize),
    request: &PostRequest,
) -> Result<AskView, ApiError> {
    let body = AskRequest {
        way,
        posts,
        request,
    };
    send_json(ASK_PATH, &body).await
}

pub async fn load_asked_idea() -> Result<PostRequest, ApiError> {
    fetch_json(&format!("{ASK_PATH}/idea")).await
}
