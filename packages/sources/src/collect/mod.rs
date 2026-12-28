mod ad_link;
mod contact;
pub mod count_text;
mod google_ads;
mod lazada;
mod meta_ads;
mod page_value;
mod shop_product;
mod shop_profile;
mod shopify;
mod site;
mod tokopedia;

pub use ad_link::{find_ad_link, AdLink};
pub use contact::{build_contact_request, read_contact};
pub use shop_product::{
    build_product_request, find_product_handle, read_new_product, read_product_page, NewProduct,
};
pub use shopify::validate_domain as validate_shop_domain;
pub use site::{build_site_request, read_site};

use kilat_core::domain::country::{validate_country, Country};
use kilat_core::domain::entity::{ProfileStrategy, ProxyStrategy, ScrapeJobRequest};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::port::Result;
use kilat_core::domain::shop::ShopDraft;
use kilat_core::domain::source_search::SearchTopic;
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
    #[serde(default)]
    pub country: Option<String>,
    #[serde(skip)]
    pub is_name: bool,
    #[serde(skip)]
    pub is_full: bool,
}

impl CollectSource {
    pub fn get_name(self) -> &'static str {
        match self {
            Self::MetaAds => "meta_ads",
            Self::GoogleAds => "google_ads",
            Self::Tokopedia => "tokopedia",
            Self::Lazada => "lazada",
            Self::Shopify => "shopify",
        }
    }

    pub fn find_by_name(name: &str) -> Option<Self> {
        serde_json::from_value(Value::from(name)).ok()
    }
}

impl CollectRequest {
    pub fn build_topic(&self) -> SearchTopic {
        let name = self.source.get_name();
        SearchTopic {
            is_name: self.is_name,
            ..SearchTopic::build(name, &self.query, self.country.as_deref())
        }
    }

    pub fn build_from_topic(topic: &SearchTopic) -> Result<Self> {
        let source = CollectSource::find_by_name(&topic.source).ok_or_else(|| {
            DomainError::InvalidInput(format!("kilat has no source \"{}\".", topic.source))
        })?;
        Ok(Self {
            source,
            query: topic.word.clone(),
            country: Some(topic.country.clone()).filter(|code| !code.is_empty()),
            is_name: topic.is_name,
            is_full: false,
        })
    }
}

#[derive(Debug)]
pub enum CollectedRows {
    Products(Vec<ProductDraft>),
    Ads(Vec<AdDraft>),
    Shop(Box<ShopDraft>, Vec<ProductDraft>),
    OtherSite,
}

struct SourcePlan {
    url: String,
    script: Option<String>,
    wait_for_api: Option<&'static str>,
}

pub fn build_job_request(request: &CollectRequest) -> Result<ScrapeJobRequest> {
    let query = validate_query(&request.query)?;
    Ok(build_page_request(build_plan(request, query)?))
}

fn build_page_request(plan: SourcePlan) -> ScrapeJobRequest {
    ScrapeJobRequest {
        url: plan.url,
        extract: Vec::new(),
        script: plan.script,
        wait_for_api: plan.wait_for_api.map(str::to_string),
        workflow: Vec::new(),
        screenshot: false,
        include_html: false,
        wait_ms: PAGE_SETTLE_MS,
        headful: false,
        geo: None,
        proxy_strategy: ProxyStrategy::default(),
        profile_strategy: ProfileStrategy::default(),
    }
}

fn find_ad_country(request: &CollectRequest) -> Result<Country> {
    let code = request.country.as_deref().unwrap_or_default();
    if code.trim().is_empty() {
        return Err(DomainError::InvalidInput(
            "This source shows ads for one country. Send a country, for example US.".to_string(),
        ));
    }
    validate_country(code)
}

fn build_ad_rows(request: &CollectRequest, mut ads: Vec<AdDraft>) -> Result<CollectedRows> {
    let country = find_ad_country(request)?;
    for ad in &mut ads {
        ad.countries = vec![country.code.to_string()];
    }
    Ok(CollectedRows::Ads(ads))
}

pub fn parse_rows(request: &CollectRequest, extracted: &Value) -> Result<CollectedRows> {
    match request.source {
        CollectSource::MetaAds => build_ad_rows(request, meta_ads::read_ads(extracted)?),
        CollectSource::GoogleAds => build_ad_rows(request, google_ads::read_ads(extracted)?),
        CollectSource::Tokopedia => {
            tokopedia::read_products(extracted).map(CollectedRows::Products)
        }
        CollectSource::Lazada => lazada::read_products(extracted).map(CollectedRows::Products),
        CollectSource::Shopify if shopify::is_other_site(extracted) => Ok(CollectedRows::OtherSite),
        CollectSource::Shopify => shopify::read_shop(extracted)
            .map(|(shop, products)| CollectedRows::Shop(Box::new(shop), products)),
    }
}

fn build_plan(request: &CollectRequest, query: &str) -> Result<SourcePlan> {
    let plan = match request.source {
        CollectSource::MetaAds => SourcePlan {
            url: meta_ads::build_url(query, find_ad_country(request)?)?,
            script: Some(meta_ads::SCRIPT.to_string()),
            wait_for_api: None,
        },
        CollectSource::GoogleAds => SourcePlan {
            url: google_ads::build_url(query, find_ad_country(request)?)?,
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
            script: Some(lazada::SCRIPT.to_string()),
            wait_for_api: None,
        },
        CollectSource::Shopify => SourcePlan {
            url: shopify::build_url(query)?,
            script: Some(shopify::build_script(request.is_full)),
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
