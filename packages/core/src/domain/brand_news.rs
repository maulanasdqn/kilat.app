use std::cmp::Reverse;

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use super::brand_index::format_name_key;
use super::brand_taste::{BrandTaste, FitReason, FittingAd};
use super::marketing::Ad;
use super::source_search::{SourceSearch, META_SOURCE};

const NEWS_DAYS: i64 = 7;
const FAILED_DAYS: i64 = 2;
const LIVE_DAYS: i64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NewsState {
    New,
    Looking,
    Quiet,
    Waiting,
    Failed,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct BrandNews {
    pub brand: String,
    pub state: NewsState,
    pub ad_count: usize,
    pub live_count: usize,
    pub ad: Option<Ad>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LookTimes {
    pub is_running: bool,
    pub looked_at: Option<DateTime<Utc>>,
    pub failed_since: Option<DateTime<Utc>>,
}

impl LookTimes {
    pub fn build(searches: &[SourceSearch], now: DateTime<Utc>) -> Self {
        let tried = searches.iter().filter_map(|search| search.tried_at);
        let is_long = |tried: &DateTime<Utc>| now - *tried >= Duration::days(FAILED_DAYS);
        Self {
            is_running: searches.iter().any(|search| search.is_running(now)),
            looked_at: searches.iter().filter_map(|search| search.looked_at).max(),
            failed_since: tried.filter(is_long).min(),
        }
    }

    pub fn find_state(&self) -> NewsState {
        if self.is_running {
            return NewsState::Looking;
        }
        match (self.failed_since, self.looked_at) {
            (Some(_), _) => NewsState::Failed,
            (None, None) => NewsState::Waiting,
            (None, Some(_)) => NewsState::Quiet,
        }
    }
}

pub(super) fn is_new(ad: &Ad, now: DateTime<Utc>) -> bool {
    let started = ad.details.started_at;
    started.is_some_and(|start| start <= now && now - start <= Duration::days(NEWS_DAYS))
}

pub(super) fn is_live(ad: &Ad) -> bool {
    let is_fresh = ad.days_since_seen.is_some_and(|days| days < LIVE_DAYS);
    let has_dates = ad.details.source == META_SOURCE || ad.details.started_at.is_some();
    is_fresh && has_dates && !ad.is_stopped
}

pub(super) fn get_rank(ad: &Ad, taste: &BrandTaste) -> [bool; 3] {
    [
        is_live(ad) && taste.is_visible(ad),
        taste.is_near(ad),
        taste.is_close(ad),
    ]
}

pub fn count_live_ads(ads: &[Ad]) -> usize {
    ads.iter().filter(|ad| is_live(ad)).count()
}

pub fn find_proven_ad(ads: Vec<Ad>) -> Option<Ad> {
    let place = ads.iter().position(is_live).unwrap_or_default();
    ads.into_iter().nth(place)
}

pub fn build_brand_news(ads: Vec<Ad>, taste: &BrandTaste, now: DateTime<Utc>) -> Vec<BrandNews> {
    let mut news: Vec<BrandNews> = Vec::new();
    for ad in ads {
        let brand = ad.details.brand.clone().unwrap_or_default();
        if !taste.is_rival(&brand) || taste.is_own(&ad) || !is_new(&ad, now) {
            continue;
        }
        let key = format_name_key(&brand);
        let known = news
            .iter_mut()
            .find(|row| format_name_key(&row.brand) == key);
        let Some(row) = known else {
            news.push(BrandNews {
                brand,
                state: NewsState::New,
                ad_count: 1,
                live_count: 0,
                ad: Some(ad),
            });
            continue;
        };
        row.ad_count += 1;
        let old = row.ad.as_ref().map(|old| get_rank(old, taste));
        if old < Some(get_rank(&ad, taste)) {
            row.ad = Some(ad);
        }
    }
    news.sort_by_key(|row| Reverse(row.ad_count));
    news
}

pub fn build_product_news(ads: Vec<Ad>, taste: &BrandTaste, now: DateTime<Utc>) -> Vec<FittingAd> {
    let fresh = ads.into_iter().filter(|ad| is_new(ad, now));
    let mut rows = taste.list_reasons(fresh);
    rows.retain(|row| matches!(row.reason, FitReason::Sells(_)));
    rows.sort_by_key(|row| Reverse(row.ad.details.started_at));
    rows
}

#[cfg(test)]
#[path = "brand_news_tests.rs"]
mod tests;
