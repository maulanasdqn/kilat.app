use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const PERSON_PRIORITY: i16 = 9;
pub const DAILY_PRIORITY: i16 = 1;
pub const SEARCH_TRIES: i32 = 4;
pub const RETRY_MINUTES: i64 = 10;
pub const SHOP_TRIES: i32 = 3;
const SHOP_RETRY_MINUTES: i64 = 5;
const SHOP_SOURCE: &str = "shopify";
const AGAIN_SECONDS: i64 = 60;
const LONGEST_WORD: usize = 100;
pub const META_SOURCE: &str = "meta_ads";
const RUN_MINUTES: i64 = 10;
const FRESH_HOURS: i64 = 24;
const MAX_WIDER: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SearchTopic {
    pub source: String,
    pub word: String,
    pub country: String,
    #[serde(default)]
    pub is_name: bool,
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
    #[serde(default)]
    pub looked_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub tried_at: Option<DateTime<Utc>>,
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
            is_name: false,
        }
    }

    pub fn build_for_name(name: &str, country: &str) -> Self {
        Self {
            is_name: true,
            ..Self::build(META_SOURCE, name, Some(country))
        }
    }

    pub fn is_valid(&self) -> bool {
        !self.word.is_empty() && self.word.chars().count() <= LONGEST_WORD
    }

    pub fn find_pause(&self) -> Duration {
        let is_shop = self.source == SHOP_SOURCE;
        Duration::minutes(if is_shop {
            SHOP_RETRY_MINUTES
        } else {
            RETRY_MINUTES
        })
    }

    pub fn is_brand_match(&self, brand: Option<&str>) -> bool {
        !self.is_name || build_search_word(brand.unwrap_or_default()) == self.word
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

    pub fn can_start_again(&self, now: DateTime<Utc>) -> bool {
        let is_lost = matches!(self.state, SearchState::Failed | SearchState::Waiting);
        is_lost && now - self.started_at > Duration::seconds(AGAIN_SECONDS)
    }

    pub fn has_next_day(&self) -> bool {
        self.state == SearchState::Failed && self.priority > DAILY_PRIORITY
    }
}

impl SearchOutcome {
    pub fn is_look(&self) -> bool {
        matches!(self.state, SearchState::Found | SearchState::Empty)
    }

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

    pub fn build_failed(pause: Option<Duration>, now: DateTime<Utc>) -> Self {
        Self {
            state: if pause.is_none() {
                SearchState::Failed
            } else {
                SearchState::Waiting
            },
            row_count: 0,
            shop_id: None,
            next_try_at: pause.map(|pause| now + pause),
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
