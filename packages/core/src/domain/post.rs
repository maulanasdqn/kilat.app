use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::error::DomainError;

pub const MAX_IDEA: usize = 300;
const MAX_LINE: usize = 200;
const MAX_TEXT: usize = 1_500;
const WRITE_MINUTES: i64 = 3;
pub const WRITE_FAILED: &str =
    "kilat could not write this. Your choice is saved, and this post does not count. Try again.";
pub const CHANGE_FAILED: &str =
    "kilat could not make this change. Your words are the same. Try again.";
const EMPTY_WORDS: &str = "Write a first line and a text.";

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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostProof {
    pub sentence: String,
    pub link: String,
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
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostDraft {
    pub ad_id: Option<Uuid>,
    pub idea: Option<String>,
    pub product: PostProduct,
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Post {
    pub id: Uuid,
    #[serde(default)]
    pub ad_id: Option<Uuid>,
    #[serde(default)]
    pub idea: Option<String>,
    pub product: PostProduct,
    pub language: String,
    pub state: PostState,
    #[serde(default)]
    pub problem: Option<String>,
    #[serde(default)]
    pub words: PostWords,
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
    pub created_at: DateTime<Utc>,
}

pub fn find_write_limit(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::minutes(WRITE_MINUTES)
}

impl PostWords {
    pub fn is_empty(&self) -> bool {
        self.first_line.is_empty() && self.text.is_empty()
    }

    pub fn build_clean(&self) -> Result<Self, DomainError> {
        let words = Self {
            first_line: format_short_text(&self.first_line, MAX_LINE),
            text: format_text(&self.text),
            last_line: format_short_text(&self.last_line, MAX_LINE),
        };
        if words.first_line.is_empty() || words.text.is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_WORDS.to_string()));
        }
        Ok(words)
    }

    pub fn list_parts(&self) -> [&str; 3] {
        [&self.first_line, &self.text, &self.last_line]
    }
}

fn format_text(text: &str) -> String {
    let lines = text.lines().map(|line| {
        let words: Vec<&str> = line.split_whitespace().collect();
        words.join(" ")
    });
    let mut kept: Vec<String> = Vec::new();
    for line in lines {
        let is_double = line.is_empty() && kept.last().is_none_or(String::is_empty);
        if !is_double {
            kept.push(line);
        }
    }
    let text: String = kept.join("\n").chars().take(MAX_TEXT).collect();
    text.trim().to_string()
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
