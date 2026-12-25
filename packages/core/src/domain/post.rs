use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::{format_long_text, format_short_text};
use super::error::DomainError;
use super::moved_work::MovedWork;
use super::place_words::PlaceWords;
use super::post_delivery::Delivery;
use super::post_lesson::PostOpening;
use super::post_plan::{PostPlan, PostedPlace};
use super::post_price::ClaimPrice;
use super::post_video::VideoWords;

pub const MAX_IDEA: usize = 300;
pub const MAX_LINE: usize = 200;
pub const MAX_TEXT: usize = 3_000;
pub const WRITE_MINUTES: i64 = 3;
pub const WRITE_FAILED: &str = "kilat could not write this. Your choice is saved. Try again.";
pub const CHANGE_FAILED: &str =
    "kilat could not make this change. Your words are the same. Try again.";
const EMPTY_WORDS: &str = "Write a first line and a text.";
const MISSING_WORDS: &str = "Write your words first.";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PostState {
    #[default]
    Writing,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PostChange {
    Shorter,
    Longer,
    FirstLine,
    Wish,
    Again,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ChangeRequest {
    pub change: PostChange,
    pub wish: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostVersion {
    pub words: PostWords,
    pub claims: Vec<PostClaim>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct PostWords {
    pub first_line: String,
    pub text: String,
    pub last_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostClaim {
    pub sentence: String,
    pub true_sentence: Option<String>,
    #[serde(default)]
    pub is_own: bool,
    #[serde(default)]
    pub needs_link: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<ClaimPrice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostProof {
    pub sentence: String,
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct PostProduct {
    pub id: Option<Uuid>,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub description: String,
    pub image_url: Option<String>,
    pub image_key: Option<String>,
    pub photos: Vec<String>,
    pub link: Option<String>,
    pub choices: Option<String>,
    pub price_read_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Post {
    pub id: Uuid,
    #[serde(default)]
    pub ad_id: Option<Uuid>,
    #[serde(default)]
    pub idea: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub like_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opening: Option<PostOpening>,
    pub product: PostProduct,
    pub language: String,
    pub state: PostState,
    #[serde(default)]
    pub problem: Option<String>,
    #[serde(default)]
    pub words: PostWords,
    #[serde(default)]
    pub place_words: Vec<PlaceWords>,
    #[serde(default)]
    pub claims: Vec<PostClaim>,
    #[serde(default)]
    pub before: Option<PostVersion>,
    #[serde(default)]
    pub proofs: Vec<PostProof>,
    #[serde(default)]
    pub change_count: i64,
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub used_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub plan: Option<PostPlan>,
    #[serde(default)]
    pub delivery: Option<Delivery>,
    #[serde(default)]
    pub posted: Vec<PostedPlace>,
    #[serde(default)]
    pub video: VideoWords,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<MovedWork>,
    pub created_at: DateTime<Utc>,
}

pub fn find_write_limit(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::minutes(WRITE_MINUTES)
}

impl PostWords {
    pub fn is_empty(&self) -> bool {
        self.first_line.is_empty() && self.text.is_empty()
    }

    fn build_short(&self) -> Self {
        Self {
            first_line: format_short_text(&self.first_line, MAX_LINE),
            text: format_long_text(&self.text, MAX_TEXT),
            last_line: format_short_text(&self.last_line, MAX_LINE),
        }
    }

    pub fn build_moved(&self) -> Result<Self, DomainError> {
        let words = self.build_short();
        if words.is_empty() {
            return Err(DomainError::InvalidInput(MISSING_WORDS.to_string()));
        }
        Ok(words)
    }

    pub fn build_clean(&self) -> Result<Self, DomainError> {
        let words = self.build_short();
        if words.first_line.is_empty() || words.text.is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_WORDS.to_string()));
        }
        Ok(words)
    }

    pub fn list_parts(&self) -> [&str; 3] {
        [&self.first_line, &self.text, &self.last_line]
    }
}

impl Post {
    pub fn build_version(&self) -> Option<PostVersion> {
        let version = PostVersion {
            words: self.words.clone(),
            claims: self.claims.clone(),
        };
        (!self.words.is_empty()).then_some(version)
    }

    pub fn is_late(&self, now: DateTime<Utc>) -> bool {
        self.state == PostState::Writing && self.started_at < find_write_limit(now)
    }

    #[must_use]
    pub fn build_current(self, now: DateTime<Utc>) -> Self {
        if !self.is_late(now) {
            return self;
        }
        self.build_failed()
    }

    #[must_use]
    pub fn build_failed(self) -> Self {
        let has_words = !self.words.is_empty();
        let (state, problem) = if has_words {
            (PostState::Ready, CHANGE_FAILED)
        } else {
            (PostState::Failed, WRITE_FAILED)
        };
        Self {
            state,
            problem: Some(problem.to_string()),
            ..self
        }
    }
}

#[cfg(test)]
#[path = "post_tests.rs"]
mod tests;
