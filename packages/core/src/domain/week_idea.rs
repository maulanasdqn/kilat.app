use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::buyer_question::BuyerQuestion;
use super::idea_ads::IdeaAd;
use super::marketing::Product;
use super::post::{Post, PostProduct};
use super::post_lesson::PostOpening;
use super::post_picture::PostPicture;
use super::post_result::PostResult;
use super::product_angle::ProductAngle;

pub const MOST_IDEAS: usize = 4;
pub const HIDE_DAYS: i64 = 28;
pub const REST_DAYS: i64 = 60;
pub const LONG_AD_DAYS: i64 = 30;
pub(super) const CAROUSEL_KEY: &str = "lesson:carousel";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IdeaReason {
    Lesson {
        opening: PostOpening,
        percent: i64,
        is_carousel: bool,
    },
    NewProduct {
        launched_at: DateTime<Utc>,
    },
    BackInStock {
        sold_days: i64,
        back_at: DateTime<Utc>,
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
        is_told: bool,
    },
    Question {
        text: String,
    },
    BestPost {
        percent: i64,
        posted_at: DateTime<Utc>,
        line: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct WeekIdea {
    pub key: String,
    pub reason: IdeaReason,
    pub product_id: Option<Uuid>,
    pub ad_id: Option<Uuid>,
    pub like_id: Option<Uuid>,
    pub question_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub picture: Option<PostPicture>,
}

#[derive(Debug, Clone, Default)]
pub struct IdeaSources {
    pub results: Vec<PostResult>,
    pub posts: Vec<Post>,
    pub products: Vec<Product>,
    pub ads: Vec<IdeaAd>,
    pub questions: Vec<BuyerQuestion>,
    pub subject: Option<PostProduct>,
    pub brand_name: String,
    pub pictures: Vec<PostPicture>,
    pub hidden: Vec<String>,
    pub must_add_picture: bool,
    pub is_told: bool,
}

impl IdeaReason {
    pub fn find_angle(&self) -> Option<ProductAngle> {
        match self {
            Self::QuietProduct { angle, .. } | Self::Subject { angle, .. } => Some(*angle),
            _ => None,
        }
    }
}

impl WeekIdea {
    pub fn is_carousel(&self) -> bool {
        matches!(
            self.reason,
            IdeaReason::Lesson {
                is_carousel: true,
                ..
            }
        )
    }

    pub(super) fn build(key: String, reason: IdeaReason) -> Self {
        Self {
            key,
            reason,
            product_id: None,
            ad_id: None,
            like_id: None,
            question_id: None,
            picture: None,
        }
    }

    pub(super) fn build_product(product: &Product, (key, reason): (String, IdeaReason)) -> Self {
        Self {
            product_id: Some(product.id),
            ..Self::build(key, reason)
        }
    }
}

#[cfg(test)]
#[path = "week_idea_tests.rs"]
mod tests;
