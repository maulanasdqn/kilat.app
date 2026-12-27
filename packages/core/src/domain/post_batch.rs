use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;
use super::post::{Post, PostProduct, PostState};
use super::post_lesson::PostOpening;
use super::product_angle::ProductAngle;
use super::weekly_posts::{FewReason, WeeklyEnd};

pub const MOST_ROWS: usize = 5;
const STOP_MINUTES: i64 = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct BatchIdea {
    pub title: String,
    pub ad_id: Option<Uuid>,
    pub idea: Option<String>,
    #[serde(default)]
    pub theme: Option<String>,
    pub like_id: Option<Uuid>,
    pub opening: Option<PostOpening>,
    pub product_id: Option<Uuid>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub question_id: Option<Uuid>,
    #[serde(default)]
    pub angle: Option<ProductAngle>,
    #[serde(default)]
    pub has_cards: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRow {
    pub idea: BatchIdea,
    pub post_id: Option<Uuid>,
    #[serde(default)]
    pub product: Option<PostProduct>,
    pub problem: Option<String>,
    #[serde(default)]
    pub needs_credits: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostBatch {
    pub workspace_id: Uuid,
    pub person_id: Option<Uuid>,
    pub rows: Vec<BatchRow>,
    pub is_open: bool,
    pub moved_at: DateTime<Utc>,
    pub seen_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weekly: Option<WeeklyEnd>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowState {
    Ready,
    Writing,
    Next,
    Waiting,
    Failed,
}

#[async_trait]
pub trait BatchRepository: Send + Sync {
    async fn start_batch(&self, batch: &PostBatch) -> Result<bool>;
    async fn open_batch(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<bool>;
    async fn close_batch(&self, workspace_id: Uuid) -> Result<()>;
    async fn find_batch(&self, workspace_id: Uuid) -> Result<Option<PostBatch>>;
    async fn save_batch_row(&self, workspace_id: Uuid, turn: (usize, &BatchRow)) -> Result<()>;
    async fn save_batch_seen(&self, workspace_id: Uuid, now: DateTime<Utc>) -> Result<()>;
    async fn list_hidden_ideas(&self, workspace_id: Uuid) -> Result<Vec<String>>;
    async fn hide_idea(&self, workspace_id: Uuid, key: &str) -> Result<()>;
    async fn restore_idea(&self, workspace_id: Uuid, key: &str) -> Result<()>;
}

pub fn find_batch_limit(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::minutes(STOP_MINUTES)
}

impl PostBatch {
    pub fn list_open_pictures(&self) -> Vec<String> {
        let rows = self.rows.iter().filter(|row| row.post_id.is_none());
        let keys = rows.filter_map(|row| row.idea.image_key.clone());
        keys.filter(|_| self.is_open).collect()
    }

    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        self.is_open && self.moved_at > find_batch_limit(now)
    }

    pub fn is_seen(&self, since: DateTime<Utc>) -> bool {
        self.seen_at.is_some_and(|seen_at| seen_at >= since)
    }

    pub fn find_state(&self, row: &BatchRow, now: DateTime<Utc>) -> RowState {
        let is_waiting = row.problem.is_none() && self.is_running(now);
        if is_waiting {
            RowState::Next
        } else {
            RowState::Failed
        }
    }

    pub fn count_waiting(&self) -> usize {
        self.rows.iter().filter(|row| row.needs_credits).count()
    }

    pub fn list_waiting(&self) -> Vec<bool> {
        let rows = self.rows.iter().filter(|row| row.needs_credits);
        rows.map(|row| row.idea.has_cards).collect()
    }

    pub fn build_end(&self, made: usize) -> Option<WeeklyEnd> {
        let end = self.weekly?;
        let reason = if self.count_waiting() > 0 {
            Some(FewReason::Credits)
        } else {
            end.reason.filter(|_| made < end.wanted)
        };
        Some(WeeklyEnd {
            made,
            reason,
            ..end
        })
    }

    pub fn has_post(&self, post_id: Uuid) -> bool {
        self.rows.iter().any(|row| row.post_id == Some(post_id))
    }
}

impl RowState {
    pub fn build_post(post: &Post) -> Self {
        match post.state {
            PostState::Writing => Self::Writing,
            PostState::Ready => Self::Ready,
            PostState::Failed => Self::Failed,
        }
    }
}

#[cfg(test)]
#[path = "post_batch_tests.rs"]
mod tests;
