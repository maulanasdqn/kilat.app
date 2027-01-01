use serde::Deserialize;
use serde::Serialize;

use crate::api::allowance_types::WriteStop;
use crate::api::credit_types::WorkCredits;
use crate::api::media::find_image_source;
use crate::api::picture_calls::PostPicture;
use crate::api::plan_types::PlanTime;
use crate::api::post_types::PostProduct;
use crate::api::result_types::PostOpening;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProductAngle {
    Reason,
    Use,
    Question,
    Detail,
    Person,
    Moment,
    Start,
    Gift,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReason {
    Lesson {
        opening: PostOpening,
        percent: i64,
        #[serde(default)]
        is_carousel: bool,
    },
    NewProduct {
        launched_at: String,
    },
    BackInStock {
        sold_days: i64,
        back_at: String,
    },
    Ad {
        brand: Option<String>,
        days: Option<i64>,
        line: String,
        is_saved: bool,
        is_market: bool,
    },
    QuietProduct {
        place: Option<i32>,
        angle: ProductAngle,
        last_days: Option<i64>,
        is_again: bool,
    },
    Subject {
        line: String,
        angle: ProductAngle,
        #[serde(default)]
        is_told: bool,
    },
    Question {
        text: String,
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
    pub question_id: Option<String>,
    pub product: Option<PostProduct>,
    #[serde(default)]
    pub picture: Option<PostPicture>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct IdeaBrand {
    pub has_products: bool,
    #[serde(default)]
    pub must_add_picture: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IdeaPage {
    pub ideas: Vec<WeekIdea>,
    #[serde(flatten)]
    pub brand: IdeaBrand,
    pub is_reading: bool,
    pub posts_left: usize,
    pub needs_email: bool,
    pub post_credits: Option<i64>,
    #[serde(default)]
    pub card_credits: Option<i64>,
    #[serde(default)]
    pub credits_left: Option<i64>,
    #[serde(default)]
    pub wait: IdeaWait,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct IdeaWait {
    pub is_closed: bool,
    pub stop: Option<WriteStop>,
    pub work: Vec<WorkCredits>,
    pub opens_at: Option<String>,
    pub has_bigger_plan: bool,
    pub has_open_bill: bool,
}

impl IdeaPage {
    pub fn is_waiting(&self) -> bool {
        self.is_reading && self.ideas.is_empty() && self.posts_left > 0
    }

    pub fn is_plan_over(&self) -> bool {
        matches!(
            self.wait.stop,
            Some(WriteStop::TrialOver | WriteStop::PlanOver)
        )
    }

    pub fn can_use_picture(&self) -> bool {
        self.brand.must_add_picture && self.posts_left > 0 && !self.ideas.is_empty()
    }

    pub fn is_stopped(&self) -> bool {
        self.posts_left == 0 && !self.wait.is_closed && !self.is_plan_over()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BatchIdea {
    pub title: String,
    pub ad_id: Option<String>,
    pub idea: Option<String>,
    pub theme: Option<String>,
    pub like_id: Option<String>,
    pub product_id: Option<String>,
    pub image_key: Option<String>,
    pub question_id: Option<String>,
    pub angle: Option<ProductAngle>,
    pub has_cards: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowState {
    Ready,
    Writing,
    Next,
    Waiting,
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
    #[serde(default)]
    pub wait: Option<BatchWait>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BatchWait {
    pub can_add: bool,
    pub count: usize,
    pub open: usize,
    pub post_credits: i64,
    pub credits: i64,
    pub cards: usize,
    pub brands: usize,
    pub stop: Option<WriteStop>,
    pub opens_at: Option<String>,
    pub has_open_bill: bool,
    pub owner: Option<String>,
}

impl BatchRow {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }

    pub fn is_unread(&self) -> bool {
        self.state == RowState::Ready && !self.is_planned
    }
}
