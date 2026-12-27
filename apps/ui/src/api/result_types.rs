use serde::Deserialize;
use serde::Serialize;

use crate::api::carousel_types::Card;
use crate::api::client::fetch_json;
use crate::api::client::send_quiet;
use crate::api::client::update_json;
use crate::api::client::ApiError;
use crate::api::early::add_zone;
use crate::api::media::find_image_source;
use crate::api::plan_calls::load_zone_value;
use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostPlace;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultNumbers {
    pub views: i64,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
    pub shares: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct UsualNumbers {
    pub views: Option<i64>,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
    pub shares: Option<i64>,
    pub rate: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ResultSum {
    pub count: Option<i64>,
    pub post_count: i64,
    pub change: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ResultSums {
    pub views: ResultSum,
    pub likes: ResultSum,
    pub comments: ResultSum,
    pub shares: ResultSum,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ResultRow {
    pub post_id: String,
    pub turn: String,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub place: PostPlace,
    pub link: Option<String>,
    #[serde(default)]
    pub is_article: bool,
    #[serde(default)]
    pub is_carousel: bool,
    #[serde(default)]
    pub card: Option<Card>,
    pub day: String,
    pub is_today: bool,
    pub numbers: Option<ResultNumbers>,
    pub rate: Option<i64>,
    pub usual: UsualNumbers,
    pub saved_time: Option<PlanTime>,
    #[serde(default)]
    pub way: Option<SavedWay>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct NextResult {
    pub post_id: String,
    pub turn: String,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub place: PostPlace,
    pub day: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SavedWay {
    pub known: i64,
    pub wanted: i64,
    pub next: NextResult,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct NextPost {
    pub post_id: String,
    pub title: String,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub places: Vec<PostPlace>,
    pub time: PlanTime,
    pub is_due: bool,
    #[serde(default)]
    pub is_article: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostOpening {
    Question,
    Number,
    Plain,
}

impl PostOpening {
    pub fn get_key(self) -> &'static str {
        match self {
            Self::Question => "question",
            Self::Number => "number",
            Self::Plain => "plain",
        }
    }

    pub fn find(key: &str) -> Option<Self> {
        let all = [Self::Question, Self::Number, Self::Plain];
        all.into_iter().find(|opening| opening.get_key() == key)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostLesson {
    pub opening: PostOpening,
    pub count: i64,
    pub total: i64,
    pub percent: Option<i64>,
    #[serde(default)]
    pub is_carousel: bool,
    pub example_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ResultPage {
    pub days: i64,
    pub has_posts: bool,
    pub count: i64,
    pub has_more: bool,
    pub sums: ResultSums,
    #[serde(default)]
    pub lesson: Option<PostLesson>,
    pub rows: Vec<ResultRow>,
    #[serde(default)]
    pub next: Option<NextPost>,
}

impl ResultSums {
    pub fn list_rows(&self) -> [(&'static str, ResultSum); 4] {
        [
            ("Views", self.views),
            ("Likes", self.likes),
            ("Comments", self.comments),
            ("Shares", self.shares),
        ]
    }
}

impl ResultRow {
    pub fn get_noun(&self) -> &'static str {
        if self.is_article {
            "article"
        } else {
            "post"
        }
    }

    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}

impl NextResult {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}

pub async fn load_results(path: String) -> Result<ResultPage, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&add_zone(&path, &zone)).await
}

pub async fn load_asked_result() -> Result<Option<ResultRow>, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/results/asked?time_zone={zone}")).await
}

pub async fn load_result(id: String, turn: String) -> Result<ResultRow, ApiError> {
    let zone = load_zone_value().await;
    fetch_json(&format!("/results/{id}/{turn}?time_zone={zone}")).await
}

pub async fn stop_question(id: &str, turn: &str) -> Result<(), ApiError> {
    send_quiet(&format!("/results/{id}/{turn}/stop"), &()).await
}

pub async fn save_result(row: &ResultRow, numbers: &ResultNumbers) -> Result<ResultRow, ApiError> {
    let path = format!("/results/{}/{}", row.post_id, row.turn);
    update_json(&path, numbers).await
}

#[cfg(test)]
#[path = "result_types_tests.rs"]
mod tests;
