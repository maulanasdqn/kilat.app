pub mod count_text;
mod google_ads;
mod lazada;
mod meta_ads;
mod page_value;
mod shop_profile;
mod shopify;
mod tokopedia;

pub use shopify::validate_domain as validate_shop_domain;

use kilat_core::domain::entity::{ProfileStrategy, ProxyStrategy, ScrapeJobRequest};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::port::Result;
use kilat_core::domain::shop::ShopDraft;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PAGE_SETTLE_MS: u32 = 5_000;
const MAX_QUERY_CHARS: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollectSource {
    MetaAds,
    GoogleAds,
    Tokopedia,
    Lazada,
    Shopify,
}

#[derive(Debug, Clone, Deserialize, utoipa::ToSchema)]
pub struct CollectRequest {
    pub source: CollectSource,
    pub query: String,
}

#[derive(Debug)]
pub enum CollectedRows {
    Products(Vec<ProductDraft>),
    Ads(Vec<AdDraft>),
    Shop(Box<ShopDraft>, Vec<ProductDraft>),
}

struct SourcePlan {
    url: String,
    script: Option<&'static str>,
    wait_for_api: Option<&'static str>,
}

pub fn build_job_request(request: &CollectRequest) -> Result<ScrapeJobRequest> {
    let query = validate_query(&request.query)?;
    let plan = build_plan(request.source, query)?;
    Ok(ScrapeJobRequest {
        url: plan.url,
        extract: Vec::new(),
        script: plan.script.map(str::to_string),
        wait_for_api: plan.wait_for_api.map(str::to_string),
        workflow: Vec::new(),
        screenshot: false,
        include_html: false,
        wait_ms: PAGE_SETTLE_MS,
        headful: false,
        geo: None,
        proxy_strategy: ProxyStrategy::default(),
        profile_strategy: ProfileStrategy::default(),
    })
}

pub fn read_rows(source: CollectSource, extracted: &Value) -> Result<CollectedRows> {
    match source {
        CollectSource::MetaAds => meta_ads::read_ads(extracted).map(CollectedRows::Ads),
        CollectSource::GoogleAds => google_ads::read_ads(extracted).map(CollectedRows::Ads),
        CollectSource::Tokopedia => {
            tokopedia::read_products(extracted).map(CollectedRows::Products)
        }
        CollectSource::Lazada => lazada::read_products(extracted).map(CollectedRows::Products),
        CollectSource::Shopify => shopify::read_shop(extracted)
            .map(|(shop, products)| CollectedRows::Shop(Box::new(shop), products)),
    }
}

fn build_plan(source: CollectSource, query: &str) -> Result<SourcePlan> {
    let plan = match source {
        CollectSource::MetaAds => SourcePlan {
            url: meta_ads::build_url(query)?,
            script: Some(meta_ads::SCRIPT),
            wait_for_api: None,
        },
        CollectSource::GoogleAds => SourcePlan {
            url: google_ads::build_url(query)?,
            script: None,
            wait_for_api: Some(google_ads::API_PART),
        },
        CollectSource::Tokopedia => SourcePlan {
            url: tokopedia::build_url(query)?,
            script: None,
            wait_for_api: Some(tokopedia::API_PART),
        },
        CollectSource::Lazada => SourcePlan {
            url: lazada::build_url(query)?,
            script: Some(lazada::SCRIPT),
            wait_for_api: None,
        },
        CollectSource::Shopify => SourcePlan {
            url: shopify::build_url(query)?,
            script: Some(shopify::SCRIPT),
            wait_for_api: None,
        },
    };
    Ok(plan)
}

fn validate_query(query: &str) -> Result<&str> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_QUERY_CHARS {
        return Err(DomainError::InvalidInput(format!(
            "The query has {} characters. Send 1 to {MAX_QUERY_CHARS} characters.",
            trimmed.chars().count()
        )));
    }
    Ok(trimmed)
}
