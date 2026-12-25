use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::port::Result;

const DAYS_TO_CHOOSE: i64 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrandTurn {
    pub id: Uuid,
    #[serde(default)]
    pub posts: i64,
    #[serde(default)]
    pub waits_from: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrandWait {
    pub id: Uuid,
    pub waits_from: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Copy)]
pub struct WaitRules {
    pub max: i64,
    pub from: DateTime<Utc>,
    pub now: DateTime<Utc>,
}

#[async_trait]
pub trait BrandWaitRepository: Send + Sync {
    async fn list_brand_turns(
        &self,
        workspace_id: Uuid,
        since: DateTime<Utc>,
    ) -> Result<Vec<BrandTurn>>;
    async fn save_brand_waits(&self, waits: &[BrandWait], now: DateTime<Utc>) -> Result<()>;
    async fn find_brand_wait(&self, workspace_id: Uuid) -> Result<Option<DateTime<Utc>>>;
}

pub fn find_month_start(now: DateTime<Utc>) -> DateTime<Utc> {
    let start = now.format("%Y-%m-01T00:00:00Z").to_string();
    start.parse().unwrap_or(now)
}

pub fn build_waits(turns: &[BrandTurn], chosen: Option<Uuid>, rules: WaitRules) -> Vec<BrandWait> {
    let mut order: Vec<&BrandTurn> = turns.iter().collect();
    order.sort_by_key(|turn| {
        (
            Some(turn.id) != chosen,
            turn.waits_from.is_some(),
            -turn.posts,
        )
    });
    let open = usize::try_from(rules.max).unwrap_or(0).max(1);
    let waits = order.into_iter().enumerate().map(|(place, turn)| {
        let started = turn.waits_from.filter(|from| *from <= rules.now);
        BrandWait {
            id: turn.id,
            waits_from: (place >= open).then(|| started.unwrap_or(rules.from)),
        }
    });
    waits.collect()
}

pub fn find_choice_start(turns: &[BrandTurn], now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let from = turns.iter().filter_map(|turn| turn.waits_from).min()?;
    (from + Duration::days(DAYS_TO_CHOOSE) > now).then_some(from)
}

#[cfg(test)]
#[path = "brand_wait_tests.rs"]
mod tests;
