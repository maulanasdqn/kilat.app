use serde::Deserialize;
use serde::Serialize;

pub use crate::api::allowance_types::Allowance;
pub use crate::api::allowance_types::CreditLine;
pub use crate::api::allowance_types::WriteStop;
use crate::api::article_types::ArticleState;
use crate::api::carousel_types::Carousel;
use crate::api::moved_types::MovedWork;
use crate::api::place_types::PlaceWords;
use crate::api::plan_types::PlanTime;
use crate::api::plan_types::PostPlan;
use crate::api::plan_types::PostedPlace;
use crate::api::plan_types::PostedTurn;
use crate::api::send_types::SendState;
use crate::api::stock_types::StockStop;
use crate::api::video_types::VideoMaker;
use crate::api::yes_calls::YesStep;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostState {
    Writing,
    Ready,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostWords {
    pub first_line: String,
    pub text: String,
    pub last_line: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceDoubt {
    Changed,
    Unread,
    Gone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct ClaimPrice {
    pub doubt: PriceDoubt,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostClaim {
    pub sentence: String,
    pub true_sentence: Option<String>,
    #[serde(default)]
    pub is_own: bool,
    #[serde(default)]
    pub needs_link: bool,
    #[serde(default)]
    pub price: Option<ClaimPrice>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct VideoWords {
    #[serde(default)]
    pub claims: Vec<PostClaim>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostVersion {
    pub words: PostWords,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct PostProduct {
    pub id: Option<String>,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub image_url: Option<String>,
    pub image_key: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
    #[serde(default)]
    pub is_sold_out: bool,
    #[serde(default)]
    pub has_more_prices: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Post {
    pub id: String,
    #[serde(default)]
    pub ad_id: Option<String>,
    pub product: PostProduct,
    pub state: PostState,
    pub problem: Option<String>,
    pub words: PostWords,
    #[serde(default)]
    pub place_words: Vec<PlaceWords>,
    pub claims: Vec<PostClaim>,
    #[serde(default)]
    pub kept_words: Vec<String>,
    #[serde(default)]
    pub before: Option<PostVersion>,
    pub used_at: Option<String>,
    pub changes_left: i64,
    pub sentence_count: usize,
    #[serde(default)]
    pub is_price_old: bool,
    #[serde(default)]
    pub price_ends_at: Option<String>,
    #[serde(default)]
    pub plan: Option<PostPlan>,
    #[serde(default)]
    pub plan_time: Option<PlanTime>,
    #[serde(default)]
    pub posted: Vec<PostedPlace>,
    #[serde(default)]
    pub round: Vec<PostedTurn>,
    #[serde(default)]
    pub is_due: bool,
    #[serde(flatten)]
    pub send: SendState,
    #[serde(flatten)]
    pub article: ArticleState,
    #[serde(default)]
    pub can_remind: bool,
    #[serde(default)]
    pub video_maker: VideoMaker,
    #[serde(default)]
    pub video: VideoWords,
    #[serde(default)]
    pub carousel: Option<Carousel>,
    #[serde(default)]
    pub moved: Option<MovedWork>,
    #[serde(default)]
    pub yes_step: YesStep,
    #[serde(default)]
    pub yes_key: String,
    #[serde(default)]
    pub stock_stop: Option<StockStop>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostRequest {
    pub ad_id: Option<String>,
    pub idea: Option<String>,
    #[serde(default)]
    pub question_id: Option<String>,
    pub like_id: Option<String>,
    pub opening: Option<crate::api::result_types::PostOpening>,
    #[serde(default)]
    pub angle: Option<crate::api::idea_types::ProductAngle>,
    pub product_id: Option<String>,
    pub product_text: Option<String>,
    pub image_key: Option<String>,
    #[serde(default)]
    pub has_no_price: bool,
    #[serde(default)]
    pub is_article: bool,
    #[serde(default)]
    pub has_cards: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PostChange {
    Shorter,
    Longer,
    FirstLine,
    Wish,
    Again,
    Line,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimChoice {
    True,
    Proof,
    Remove,
    Yes,
    Edit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClaimRequest {
    pub sentence: String,
    pub choice: ClaimChoice,
    pub link: Option<String>,
}

impl Post {
    pub fn has_open_claim(&self) -> bool {
        !self.claims.is_empty() || !self.video.claims.is_empty()
    }

    pub fn is_out(&self) -> bool {
        self.used_at.is_some() || !self.posted.is_empty()
    }

    pub fn has_video_claim(&self) -> bool {
        self.claims.is_empty() && !self.video.claims.is_empty()
    }
}

impl PostWords {
    pub fn is_empty(&self) -> bool {
        self.first_line.is_empty() && self.text.is_empty()
    }

    pub fn build_text(&self) -> String {
        let parts = [&self.first_line, &self.text, &self.last_line];
        let parts: Vec<&str> = parts
            .into_iter()
            .map(String::as_str)
            .filter(|part| !part.is_empty())
            .collect();
        parts.join("\n\n")
    }
}
