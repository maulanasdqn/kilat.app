use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::source_search::SearchVisit;

const LONG_MINUTES: i64 = 1;
const MAIL_MINUTES: i64 = 10;
const LAST_HOURS: i64 = 48;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchWait {
    pub catalog_id: Uuid,
    pub workspace_id: Uuid,
    pub person_id: Uuid,
    pub word: String,
    pub country: String,
    pub asked_at: DateTime<Utc>,
}

impl SearchWait {
    pub fn build_visit(&self) -> SearchVisit {
        SearchVisit {
            word: self.word.clone(),
            country: self.country.clone(),
        }
    }

    pub fn is_long(&self, now: DateTime<Utc>) -> bool {
        now - self.asked_at >= Duration::minutes(LONG_MINUTES)
    }

    pub fn can_send_mail(&self, now: DateTime<Utc>) -> bool {
        now - self.asked_at >= Duration::minutes(MAIL_MINUTES)
    }

    pub fn is_old(&self, now: DateTime<Utc>) -> bool {
        now - self.asked_at >= Duration::hours(LAST_HOURS)
    }
}

#[cfg(test)]
#[path = "search_wait_tests.rs"]
mod tests;
