use std::cmp::Reverse;

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;
use super::port::Result;
use super::post::Post;
use super::post_place::PostedPlace;

const MAX_COUNT: i64 = 100_000_000_000;
const NEW_HOURS: i64 = 24;
const ASK_DAYS: i64 = 7;
const SMALL_COUNT: &str = "A number cannot be less than 0.";
const LARGE_COUNT: &str = "This number is too large. Check it in the app.";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ResultNumbers {
    pub views: i64,
    #[serde(default)]
    pub likes: Option<i64>,
    #[serde(default)]
    pub comments: Option<i64>,
    #[serde(default)]
    pub shares: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedNumbers {
    pub post_id: Uuid,
    pub turn: String,
    pub numbers: ResultNumbers,
    pub saved_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostResult {
    pub post: Post,
    pub posted: PostedPlace,
    pub saved: Option<SavedNumbers>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    Views,
    Likes,
    Comments,
    Shares,
}

#[async_trait]
pub trait ResultRepository: Send + Sync {
    async fn list_posted(&self, workspace_id: Uuid) -> Result<Vec<Post>>;
    async fn list_numbers(&self, workspace_id: Uuid) -> Result<Vec<SavedNumbers>>;
    async fn save_numbers(&self, workspace_id: Uuid, saved: &SavedNumbers) -> Result<()>;
}

impl ResultKind {
    pub fn get_count(self, numbers: &ResultNumbers) -> Option<i64> {
        match self {
            Self::Views => Some(numbers.views),
            Self::Likes => numbers.likes,
            Self::Comments => numbers.comments,
            Self::Shares => numbers.shares,
        }
    }
}

impl ResultNumbers {
    pub fn validate(&self) -> std::result::Result<(), DomainError> {
        let counts = [Some(self.views), self.likes, self.comments, self.shares];
        let build_error = |text: &str| Err(DomainError::InvalidInput(text.to_string()));
        if counts.iter().flatten().any(|count| *count < 0) {
            return build_error(SMALL_COUNT);
        }
        if counts.iter().flatten().any(|count| *count > MAX_COUNT) {
            return build_error(LARGE_COUNT);
        }
        Ok(())
    }
}

impl PostedPlace {
    pub fn build_turn(&self) -> String {
        let place = self.place.get_name().to_lowercase();
        let moment = self.marked_at.unwrap_or(self.posted_at);
        format!("{place}-{}", moment.timestamp_micros())
    }
}

impl PostResult {
    pub fn find_count(&self, kind: ResultKind) -> Option<i64> {
        let saved = self.saved.as_ref()?;
        kind.get_count(&saved.numbers)
    }

    fn can_ask(&self, now: DateTime<Utc>) -> bool {
        let age = now - self.posted.posted_at;
        let is_time = age >= Duration::hours(NEW_HOURS) && age < Duration::days(ASK_DAYS);
        self.saved.is_none() && is_time
    }
}

pub fn list_results(posts: Vec<Post>, numbers: &[SavedNumbers]) -> Vec<PostResult> {
    let mut results = Vec::new();
    for post in posts {
        for posted in &post.posted {
            let turn = posted.build_turn();
            let is_own = |row: &&SavedNumbers| row.post_id == post.id && row.turn == turn;
            results.push(PostResult {
                post: post.clone(),
                posted: posted.clone(),
                saved: numbers.iter().find(is_own).cloned(),
            });
        }
    }
    results.sort_by_key(|row| Reverse(row.posted.posted_at));
    results
}

pub fn find_asked_result(results: &[PostResult], now: DateTime<Utc>) -> Option<&PostResult> {
    results.iter().find(|row| row.can_ask(now))
}

#[cfg(test)]
#[path = "post_result_tests.rs"]
mod tests;
