use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use super::shop_facts::RecentAds;

pub const FIGURE_WEEKS: i64 = 12;
const WEEK_DAYS: i64 = 7;
const MOST_COUNTRIES: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AdWeek {
    pub week_start: NaiveDate,
    pub live_count: i64,
    pub started_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct LaunchWeek {
    pub week_start: NaiveDate,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PriceSpread {
    pub lowest: i64,
    pub highest: i64,
    pub average: i64,
    pub priced_count: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ShopFigures {
    pub ad_weeks: Vec<AdWeek>,
    #[serde(default)]
    pub ads_since: Option<DateTime<Utc>>,
    pub launch_weeks: Vec<LaunchWeek>,
    pub prices: Option<PriceSpread>,
    #[serde(default)]
    pub ad_countries: Vec<CountryCount>,
    #[serde(default)]
    pub recent_ads: RecentAds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CountryCount {
    pub country: String,
    pub ad_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AdSpan {
    pub start_order: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    #[serde(default)]
    pub countries: Vec<String>,
}

fn find_week_start(day: NaiveDate) -> NaiveDate {
    let back = i64::from(day.weekday().num_days_from_monday());
    day - Duration::days(back)
}

pub fn list_week_starts(now: DateTime<Utc>) -> Vec<NaiveDate> {
    let this_week = find_week_start(now.date_naive());
    let first = this_week - Duration::days(WEEK_DAYS * (FIGURE_WEEKS - 1));
    (0..FIGURE_WEEKS)
        .map(|week| first + Duration::days(WEEK_DAYS * week))
        .collect()
}

fn count_matches<T>(items: &[T], is_match: impl Fn(&T) -> bool) -> i64 {
    let count = items.iter().filter(|item| is_match(item)).count();
    i64::try_from(count).unwrap_or(i64::MAX)
}

fn is_inside(day: NaiveDate, week_start: NaiveDate) -> bool {
    day >= week_start && day < week_start + Duration::days(WEEK_DAYS)
}

pub fn build_ad_weeks(
    spans: &[AdSpan],
    (since, now): (Option<DateTime<Utc>>, DateTime<Utc>),
) -> Vec<AdWeek> {
    let build = |week_start: NaiveDate| {
        let week_end = week_start + Duration::days(WEEK_DAYS);
        AdWeek {
            week_start,
            live_count: count_matches(spans, |span| {
                span.start_order.date_naive() < week_end
                    && span.last_seen_at.date_naive() >= week_start
            }),
            started_count: count_matches(spans, |span| {
                is_inside(span.start_order.date_naive(), week_start)
            }),
        }
    };
    let first = since.map(|since| find_week_start(since.date_naive()));
    let weeks = list_week_starts(now).into_iter();
    weeks
        .filter(|week| first.is_some_and(|first| *week >= first))
        .map(build)
        .collect()
}

pub fn build_launch_weeks(launches: &[DateTime<Utc>], now: DateTime<Utc>) -> Vec<LaunchWeek> {
    let build = |week_start: NaiveDate| LaunchWeek {
        week_start,
        count: count_matches(launches, |launch| {
            is_inside(launch.date_naive(), week_start)
        }),
    };
    list_week_starts(now).into_iter().map(build).collect()
}

pub fn count_ad_countries(spans: &[AdSpan]) -> Vec<CountryCount> {
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    for span in spans {
        let countries: BTreeSet<String> = span
            .countries
            .iter()
            .map(|code| code.to_uppercase())
            .collect();
        for country in countries.into_iter().filter(|code| !code.is_empty()) {
            *counts.entry(country).or_default() += 1;
        }
    }
    let mut rows: Vec<CountryCount> = counts
        .into_iter()
        .map(|(country, ad_count)| CountryCount { country, ad_count })
        .collect();
    rows.sort_by(|left, right| {
        right
            .ad_count
            .cmp(&left.ad_count)
            .then_with(|| left.country.cmp(&right.country))
    });
    rows.truncate(MOST_COUNTRIES);
    rows
}

#[cfg(test)]
#[path = "shop_figures_tests.rs"]
mod tests;
