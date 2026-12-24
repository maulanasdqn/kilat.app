use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::BrandProfile;
use super::port::Result;

pub const PERSON_PRIORITY: i16 = 9;
pub const DAILY_PRIORITY: i16 = 1;
pub const SEARCH_TRIES: i32 = 4;
pub const RETRY_MINUTES: i64 = 10;
pub const META_SOURCE: &str = "meta_ads";
const RUN_MINUTES: i64 = 10;
const FRESH_HOURS: i64 = 24;
const MAX_WIDER: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchTopic {
    pub source: String,
    pub word: String,
    pub country: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SearchState {
    Running,
    Found,
    Empty,
    Waiting,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSearch {
    #[serde(flatten)]
    pub topic: SearchTopic,
    pub state: SearchState,
    pub priority: i16,
    pub row_count: i64,
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub shop_id: Option<Uuid>,
    pub next_try_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SearchOutcome {
    pub state: SearchState,
    pub row_count: i64,
    pub shop_id: Option<Uuid>,
    pub next_try_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchVisit {
    pub word: String,
    pub country: String,
}

#[async_trait]
pub trait SearchRepository: Send + Sync {
    async fn find_search(
        &self,
        catalog_id: Uuid,
        topic: &SearchTopic,
    ) -> Result<Option<SourceSearch>>;
    async fn try_start_search(
        &self,
        catalog_id: Uuid,
        (topic, priority): (&SearchTopic, i16),
    ) -> Result<bool>;
    async fn save_search_job(
        &self,
        catalog_id: Uuid,
        (topic, job_id): (&SearchTopic, Uuid),
    ) -> Result<()>;
    async fn delete_search(&self, catalog_id: Uuid, topic: &SearchTopic) -> Result<()>;
    async fn find_job_search(&self, job_id: Uuid) -> Result<Option<SourceSearch>>;
    async fn save_outcome(&self, job_id: Uuid, outcome: &SearchOutcome) -> Result<()>;
    async fn list_failed(&self, catalog_id: Uuid) -> Result<Vec<SourceSearch>>;
    async fn save_visit(&self, workspace_id: Uuid, visit: &SearchVisit) -> Result<()>;
    async fn list_visits(&self, workspace_id: Uuid, limit: i64) -> Result<Vec<SearchVisit>>;
    async fn try_take_slot(&self, key: &str, limit: i64) -> Result<bool>;
}

pub fn build_search_word(text: &str) -> String {
    let lowered = text.to_lowercase();
    lowered.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl SearchTopic {
    pub fn build(source: &str, word: &str, country: Option<&str>) -> Self {
        Self {
            source: source.to_string(),
            word: build_search_word(word),
            country: country.unwrap_or_default().trim().to_uppercase(),
        }
    }

    pub fn build_for_brand(profile: &BrandProfile) -> Option<Self> {
        let word = profile.details.product_types.first()?;
        let country = profile.countries.first()?;
        Some(Self::build(META_SOURCE, word, Some(country)))
    }
}

impl SourceSearch {
    pub fn is_running(&self, now: DateTime<Utc>) -> bool {
        let is_recent = now - self.started_at < Duration::minutes(RUN_MINUTES);
        self.state == SearchState::Running && is_recent
    }

    pub fn is_open(&self, now: DateTime<Utc>, priority: i16) -> bool {
        match self.state {
            SearchState::Running => self.priority < priority || !self.is_running(now),
            SearchState::Waiting => self
                .next_try_at
                .is_none_or(|next| now - next > Duration::minutes(RUN_MINUTES)),
            SearchState::Found | SearchState::Empty | SearchState::Failed => {
                let is_old = now - self.started_at >= Duration::hours(FRESH_HOURS);
                priority <= DAILY_PRIORITY || is_old
            }
        }
    }

    pub fn has_next_day(&self) -> bool {
        self.state == SearchState::Failed && self.priority > DAILY_PRIORITY
    }
}

impl SearchOutcome {
    pub fn build_found(row_count: usize) -> Self {
        let state = if row_count == 0 {
            SearchState::Empty
        } else {
            SearchState::Found
        };
        Self {
            state,
            row_count: i64::try_from(row_count).unwrap_or(i64::MAX),
            shop_id: None,
            next_try_at: None,
        }
    }

    pub fn build_shop(shop_id: Uuid, product_count: usize) -> Self {
        Self {
            state: SearchState::Found,
            shop_id: Some(shop_id),
            ..Self::build_found(product_count)
        }
    }

    pub fn build_failed(is_last: bool, now: DateTime<Utc>) -> Self {
        let next = now + Duration::minutes(RETRY_MINUTES);
        Self {
            state: if is_last {
                SearchState::Failed
            } else {
                SearchState::Waiting
            },
            row_count: 0,
            shop_id: None,
            next_try_at: (!is_last).then_some(next),
        }
    }
}

pub fn build_wider_words(word: &str) -> Vec<String> {
    let parts: Vec<&str> = word.split_whitespace().collect();
    let count = parts.len();
    let mut wider: Vec<String> = Vec::new();
    for start in 1..count {
        wider.push(parts[start..].join(" "));
    }
    if count > 2 {
        wider.insert(1, parts[..count - 1].join(" "));
    }
    wider.truncate(MAX_WIDER);
    wider
}

pub fn format_month(now: DateTime<Utc>) -> String {
    now.format("%Y-%m").to_string()
}

#[cfg(test)]
#[path = "source_search_tests.rs"]
mod tests;
