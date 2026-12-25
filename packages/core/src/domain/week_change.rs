use std::cmp::Reverse;

use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::brand_news::{is_live, BrandNews};
use super::brand_profile::format_short_text;
use super::brand_taste::BrandTaste;
use super::marketing::Ad;
use super::source_search::GOOGLE_SOURCE;

pub const MAX_CHANGES: usize = 3;
pub const DAY_STEPS: [i64; 3] = [90, 60, 30];
const STEP_DAYS: i64 = 10;
const LONGEST_NAME: usize = 80;
const MAX_KEYS: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PriceDrop {
    pub shop_id: Uuid,
    pub shop_name: String,
    pub count: usize,
    pub since: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct WeekFacts {
    pub news: Vec<BrandNews>,
    pub drops: Vec<PriceDrop>,
    pub running: Vec<Ad>,
}

#[derive(Debug, Clone)]
pub struct NewAds {
    pub brand: String,
    pub count: usize,
    pub is_closest: bool,
    pub ad: Ad,
}

#[derive(Debug, Clone)]
pub enum WeekChange {
    NewAds(Box<NewAds>),
    LowerPrices(PriceDrop),
    LongAd(Box<Ad>),
}

pub fn find_ad_name(ad: &Ad) -> Option<String> {
    let body = ad.details.body.as_deref().unwrap_or_default();
    if ad.details.source == GOOGLE_SOURCE && body.trim().is_empty() {
        return None;
    }
    let name = format_short_text(&ad.details.title, LONGEST_NAME);
    (!name.is_empty()).then(|| format!("“{name}”"))
}

fn find_day_step(ad: &Ad) -> Option<i64> {
    let days = ad.days_running?;
    let mut steps = DAY_STEPS.into_iter();
    steps.find(|step| (*step..step + STEP_DAYS).contains(&days))
}

fn build_new(row: BrandNews, taste: &BrandTaste) -> Option<WeekChange> {
    let ad = row
        .ad
        .filter(|ad| row.ad_count > 0 && is_live(ad) && taste.is_visible(ad))?;
    Some(WeekChange::NewAds(Box::new(NewAds {
        brand: row.brand,
        count: row.ad_count,
        is_closest: taste.is_close(&ad),
        ad,
    })))
}

fn is_long_rival(ad: &Ad, taste: &BrandTaste) -> bool {
    let brand = ad.details.brand.as_deref().unwrap_or_default();
    let is_open = is_live(ad) && taste.is_visible(ad);
    is_open && taste.is_rival(brand) && !taste.is_own(ad) && find_day_step(ad).is_some()
}

pub fn list_week_changes(facts: WeekFacts, taste: &BrandTaste, sent: &[String]) -> Vec<WeekChange> {
    let new = facts.news.into_iter();
    let new = new.filter_map(|row| build_new(row, taste));
    let mut drops = facts.drops;
    drops.retain(|drop| drop.count > 0);
    drops.sort_by_key(|drop| Reverse(drop.count));
    let mut long = facts.running;
    long.retain(|ad| is_long_rival(ad, taste));
    long.sort_by_key(|ad| Reverse(ad.days_running));
    let mut changes: Vec<WeekChange> = new
        .chain(drops.into_iter().map(WeekChange::LowerPrices))
        .chain(long.into_iter().map(|ad| WeekChange::LongAd(Box::new(ad))))
        .collect();
    changes.retain(|change| !sent.contains(&change.build_key()));
    changes.truncate(MAX_CHANGES);
    changes
}

pub fn join_keys(changes: &[WeekChange], sent: Vec<String>) -> Vec<String> {
    let new = changes.iter().map(WeekChange::build_key);
    let new = new.filter(|key| !sent.contains(key)).collect::<Vec<_>>();
    new.into_iter().chain(sent).take(MAX_KEYS).collect()
}

impl WeekChange {
    pub fn find_ad(&self) -> Option<&Ad> {
        match self {
            Self::NewAds(new) => Some(&new.ad),
            Self::LowerPrices(_) => None,
            Self::LongAd(ad) => Some(ad),
        }
    }

    pub fn build_key(&self) -> String {
        match self {
            Self::NewAds(new) => format!("new:{}", new.ad.id),
            Self::LowerPrices(drop) => {
                format!("prices:{}:{}", drop.shop_id, drop.since.date_naive())
            }
            Self::LongAd(ad) => {
                let days = find_day_step(ad).unwrap_or_default();
                format!("long:{days}:{}", ad.id)
            }
        }
    }
}

#[cfg(test)]
#[path = "week_change_tests.rs"]
mod tests;
