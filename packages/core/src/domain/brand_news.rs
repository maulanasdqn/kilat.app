use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use super::brand_index::format_name_key;
use super::brand_taste::BrandTaste;
use super::marketing::Ad;

const NEWS_DAYS: i64 = 7;

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct BrandNews {
    pub brand: String,
    pub ad_count: usize,
    pub ad: Ad,
}

fn is_new(ad: &Ad, now: DateTime<Utc>) -> bool {
    let started = ad.details.started_at;
    started.is_some_and(|start| start <= now && now - start <= Duration::days(NEWS_DAYS))
}

pub fn build_brand_news(ads: Vec<Ad>, taste: &BrandTaste, now: DateTime<Utc>) -> Vec<BrandNews> {
    let mut news: Vec<BrandNews> = Vec::new();
    for ad in ads {
        let brand = ad.details.brand.clone().unwrap_or_default();
        let key = format_name_key(&brand);
        let is_followed = taste.rivals.iter().any(|name| format_name_key(name) == key);
        if !is_followed || taste.is_own(&ad) || !is_new(&ad, now) {
            continue;
        }
        let known = news
            .iter_mut()
            .find(|row| format_name_key(&row.brand) == key);
        match known {
            Some(row) => {
                row.ad_count += 1;
                if !taste.is_near(&row.ad) && taste.is_near(&ad) {
                    row.ad = ad;
                }
            }
            None => news.push(BrandNews {
                brand,
                ad_count: 1,
                ad,
            }),
        }
    }
    news.sort_by_key(|row| std::cmp::Reverse(row.ad_count));
    news
}

#[cfg(test)]
#[path = "brand_news_tests.rs"]
mod tests;
