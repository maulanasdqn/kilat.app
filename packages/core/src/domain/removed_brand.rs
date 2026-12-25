use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::own_brand::BrandOwner;
use super::port::Result;

pub const DAYS_TO_RESTORE: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RemovedBrand {
    pub id: Uuid,
    pub removed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestoreResult {
    Restored,
    Full,
    Missing,
}

#[derive(Debug, Clone, Copy)]
pub struct RestoreRules {
    pub max: i64,
    pub now: DateTime<Utc>,
}

pub fn format_last_day(removed_at: DateTime<Utc>) -> String {
    let last = removed_at + Duration::days(DAYS_TO_RESTORE);
    last.format("%B %-d").to_string()
}

pub fn find_oldest_removal(now: DateTime<Utc>) -> DateTime<Utc> {
    now - Duration::days(DAYS_TO_RESTORE + 1)
}

#[async_trait]
pub trait RemovedBrandRepository: Send + Sync {
    async fn list_removed_brands(
        &self,
        person_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Vec<RemovedBrand>>;
    async fn remove_own_brand(&self, owner: BrandOwner, now: DateTime<Utc>) -> Result<bool>;
    async fn restore_own_brand(
        &self,
        owner: BrandOwner,
        rules: RestoreRules,
    ) -> Result<RestoreResult>;
}

#[cfg(test)]
#[path = "removed_brand_tests.rs"]
mod tests;
