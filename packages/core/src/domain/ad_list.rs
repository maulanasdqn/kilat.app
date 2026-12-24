use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ad_fit::AdFit;
use super::brand_follow::BrandScope;
use super::list_page::ListFilter;
use super::product_change::ProductLink;

const WEB_PREFIXES: [&str; 2] = ["https://", "http://"];
const WWW_PREFIX: &str = "www.";
const DOMAIN_ENDS: [char; 4] = ['/', '?', '#', ':'];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdSort {
    #[default]
    Recent,
    Running,
    Newest,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdMedia {
    #[default]
    All,
    Video,
    Image,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AdvertiserSort {
    #[default]
    Ads,
    Running,
    Recent,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdFilter {
    pub list: ListFilter,
    pub sort: AdSort,
    pub media: AdMedia,
    pub domain: Option<String>,
    pub brand: Option<String>,
    pub min_days: Option<i64>,
    pub shop_domains: Option<Vec<String>>,
    pub product: Option<ProductLink>,
    pub countries: Vec<String>,
    pub fit: Option<AdFit>,
}

impl AdFilter {
    pub fn build_default(list: ListFilter) -> Self {
        Self {
            list,
            sort: AdSort::default(),
            media: AdMedia::default(),
            domain: None,
            brand: None,
            min_days: None,
            shop_domains: None,
            product: None,
            countries: Vec::new(),
            fit: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdvertiserFilter {
    pub list: ListFilter,
    pub sort: AdvertiserSort,
    pub countries: Vec<String>,
    pub scope: BrandScope,
}

impl AdvertiserFilter {
    pub fn build_default(list: ListFilter) -> Self {
        Self {
            list,
            sort: AdvertiserSort::default(),
            countries: Vec::new(),
            scope: BrandScope::default(),
        }
    }

    pub fn is_row_match(&self, row: &Advertiser) -> bool {
        let texts = [Some(row.brand.as_str()), row.landing_domain.as_deref()];
        self.list.is_text_match(&texts) && self.scope.is_match(row)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Advertiser {
    pub brand: String,
    pub ad_count: i64,
    pub video_count: i64,
    pub first_started_at: Option<DateTime<Utc>>,
    pub longest_days: Option<i64>,
    pub landing_domain: Option<String>,
    pub shop_id: Option<Uuid>,
    pub last_seen_at: DateTime<Utc>,
}

pub fn build_landing_domain(url: &str) -> Option<String> {
    let lowered = url.trim().to_lowercase();
    let rest = WEB_PREFIXES
        .iter()
        .find_map(|prefix| lowered.strip_prefix(prefix))?;
    let host = rest.split(DOMAIN_ENDS).next()?;
    let domain = host.strip_prefix(WWW_PREFIX).unwrap_or(host);
    let is_domain = domain.contains('.') && !domain.ends_with('.');
    is_domain.then(|| domain.to_string())
}

pub fn count_running_days(
    started_at: Option<DateTime<Utc>>,
    last_seen_at: DateTime<Utc>,
) -> Option<i64> {
    started_at.map(|start| (last_seen_at - start).num_days().max(0))
}

pub fn is_media_match(media: AdMedia, has_video: bool) -> bool {
    match media {
        AdMedia::All => true,
        AdMedia::Video => has_video,
        AdMedia::Image => !has_video,
    }
}

#[cfg(test)]
#[path = "ad_list_tests.rs"]
mod tests;
