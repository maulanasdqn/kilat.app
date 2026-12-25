use serde::Deserialize;
use serde::Serialize;

use crate::api::media::find_image_source;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::PostProduct;
use crate::api::result_types::PostOpening;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReason {
    Lesson {
        opening: PostOpening,
        percent: i64,
    },
    NewProduct {
        launched_at: String,
    },
    Ad {
        brand: Option<String>,
        days: Option<i64>,
        line: String,
        is_saved: bool,
    },
    QuietProduct {
        place: Option<i32>,
    },
    Subject {
        line: String,
    },
    BestPost {
        percent: i64,
        posted_at: String,
        line: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WeekIdea {
    pub key: String,
    pub reason: IdeaReason,
    pub ad_id: Option<String>,
    pub like_id: Option<String>,
    pub product: Option<PostProduct>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IdeaPage {
    pub ideas: Vec<WeekIdea>,
    pub has_products: bool,
    pub is_reading: bool,
    pub posts_left: usize,
    pub needs_email: bool,
    pub post_credits: Option<i64>,
}

impl IdeaPage {
    pub fn is_waiting(&self) -> bool {
        self.is_reading && self.ideas.is_empty() && self.posts_left > 0
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BatchIdea {
    pub title: String,
    pub ad_id: Option<String>,
    pub idea: Option<String>,
    pub like_id: Option<String>,
    pub product_id: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowState {
    Ready,
    Writing,
    Next,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BatchRow {
    pub place: usize,
    pub state: RowState,
    pub title: String,
    pub post_id: Option<String>,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub problem: Option<String>,
    pub time: Option<PlanTime>,
    pub is_planned: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostBatch {
    pub is_running: bool,
    pub ready: usize,
    pub can_mail: bool,
    pub rows: Vec<BatchRow>,
}

impl BatchRow {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }

    pub fn is_unread(&self) -> bool {
        self.state == RowState::Ready && !self.is_planned
    }
}
