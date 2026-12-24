use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::marketing::ProductSnapshot;

pub const MIN_PLACED_PRODUCTS: i64 = 10;
pub const FRESH_DAYS: i64 = 7;
const NEW_DAYS: i64 = 30;
const PLACE_DAYS: i64 = 30;
const MAX_NEW_PLACE: i32 = 10;
const NEW_START_PLACE: f64 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProductMove {
    Climbed { from: i32, to: i32 },
    New { place: i32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RecentPlaces {
    pub place: i32,
    pub first_place: i32,
    pub since: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PlaceHistory {
    pub place_before: Option<i32>,
    pub placed_count: i64,
    pub seen_at: Option<DateTime<Utc>>,
    pub launched_at: Option<DateTime<Utc>>,
    pub shop_since: Option<DateTime<Utc>>,
}

impl PlaceHistory {
    fn is_new(&self, now: DateTime<Utc>) -> bool {
        let first_day = now - Duration::days(NEW_DAYS);
        let seen_at = self.seen_at.unwrap_or(now);
        let is_shop_older = self
            .shop_since
            .is_some_and(|since| since <= seen_at - Duration::days(1));
        seen_at > first_day
            && is_shop_older
            && self.launched_at.is_none_or(|launch| launch > first_day)
    }

    pub fn find_move(&self, place: Option<i32>, now: DateTime<Utc>) -> Option<ProductMove> {
        let place = place.filter(|place| *place > 0)?;
        if self.placed_count < MIN_PLACED_PRODUCTS {
            return None;
        }
        if place <= MAX_NEW_PLACE && self.is_new(now) {
            return Some(ProductMove::New { place });
        }
        let from = self.place_before.filter(|before| *before > place)?;
        Some(ProductMove::Climbed { from, to: place })
    }
}

impl ProductMove {
    pub fn get_score(self) -> f64 {
        match self {
            Self::Climbed { from, to } => f64::from(from) / f64::from(to.max(1)),
            Self::New { place } => NEW_START_PLACE / f64::from(place.max(1)),
        }
    }
}

pub fn is_fresh(updated_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    updated_at > now - Duration::days(FRESH_DAYS)
}

pub fn find_recent_places(
    snapshots: &[ProductSnapshot],
    now: DateTime<Utc>,
) -> Option<RecentPlaces> {
    let start = now - Duration::days(PLACE_DAYS);
    let recent = snapshots.iter().filter(|row| row.captured_at >= start);
    let known: Vec<_> = recent
        .filter_map(|row| Some((row.sales_rank?, row.captured_at)))
        .collect();
    let (first_place, since) = *known.first()?;
    let (place, _) = *known.last()?;
    Some(RecentPlaces {
        place,
        first_place,
        since,
    })
}

#[cfg(test)]
#[path = "product_place_tests.rs"]
mod tests;
