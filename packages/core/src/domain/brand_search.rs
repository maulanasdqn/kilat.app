use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::BrandProfile;
use super::port::Result;

const RUN_MINUTES: i64 = 3;
const FRESH_HOURS: i64 = 24;
const RETRY_MINUTES: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchTopic {
    pub product_type: String,
    pub country: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchState {
    Running,
    Found,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrandSearch {
    pub state: SearchState,
    pub started_at: DateTime<Utc>,
}

#[async_trait]
pub trait SearchRepository: Send + Sync {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<BrandSearch>>;
    async fn try_start_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<bool>;
    async fn save_search(
        &self,
        catalog_id: Uuid,
        (topic, state): (&SearchTopic, SearchState),
    ) -> Result<()>;
    async fn try_take_read(&self, month: &str, limit: i64) -> Result<bool>;
}

impl SearchTopic {
    pub fn build(profile: &BrandProfile) -> Option<Self> {
        Some(Self {
            product_type: profile.details.product_types.first()?.clone(),
            country: profile.countries.first()?.clone(),
        })
    }
}

impl SearchState {
    pub fn find_open_time(self, now: DateTime<Utc>) -> DateTime<Utc> {
        let pause = match self {
            Self::Running => Duration::minutes(RUN_MINUTES),
            Self::Found => Duration::hours(FRESH_HOURS),
            Self::Failed => Duration::minutes(RETRY_MINUTES),
        };
        now - pause
    }
}

impl BrandSearch {
    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        let is_recent = now - self.started_at < Duration::minutes(RUN_MINUTES);
        self.state == SearchState::Running && is_recent
    }

    pub fn is_open(&self, now: DateTime<Utc>) -> bool {
        self.started_at <= self.state.find_open_time(now)
    }
}

pub fn format_month(now: DateTime<Utc>) -> String {
    now.format("%Y-%m").to_string()
}

#[cfg(test)]
#[path = "brand_search_tests.rs"]
mod tests;
