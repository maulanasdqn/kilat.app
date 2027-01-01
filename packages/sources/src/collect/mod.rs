mod ad_link;
mod contact;
pub mod count_text;
mod facebook_page;
mod google_ads;
mod lazada;
mod meta_ads;
mod page_value;
#[path = "plan.rs"]
mod plan;
mod shop_product;
mod shop_profile;
mod shopify;
mod site;
mod tiktok_profile;
mod tokopedia;

pub use ad_link::{find_ad_link, AdLink};
pub use contact::{build_contact_request, read_contact};
pub use shop_product::{
    build_product_request, find_product_handle, read_new_product, read_product_page, NewProduct,
};
pub use shopify::validate_domain as validate_shop_domain;
pub use site::{build_site_request, read_site};

use plan::{build_long_script, build_page_request, build_plan, SourcePlan};

use kilat_core::domain::country::{validate_country, Country};
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{AdDraft, ProductDraft};
use kilat_core::domain::port::Result;
use kilat_core::domain::shop::ShopDraft;
use kilat_core::domain::source_search::SearchTopic;
use kilat_core::domain::tiktok_profile::TikTokProfile;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const PAGE_SETTLE_MS: u32 = 5_000;
const MAX_QUERY_CHARS: usize = 100;
const PAGE_SCRIPT_SECONDS: u32 = 65;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CollectSource {
    MetaAds,
    MetaPage,
    FacebookPage,
    TiktokProfile,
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
            Self::MetaPage => "meta_page",
            Self::FacebookPage => "facebook_page",
            Self::TiktokProfile => "tiktok_profile",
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
    MetaPage(Option<String>),
    TiktokProfile(Option<Box<TikTokProfile>>),
    OtherSite,
}

pub fn build_job_request(request: &CollectRequest) -> Result<ScrapeJobRequest> {
    let query = validate_query(&request.query)?;
    let page = build_page_request(build_plan(request, query)?);
    let is_page_search = request.source == CollectSource::MetaPage;
    Ok(if is_page_search {
        build_long_script(page, PAGE_SCRIPT_SECONDS)
    } else {
        page
    })
}

pub(crate) fn find_ad_country(request: &CollectRequest) -> Result<Country> {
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
        CollectSource::MetaAds | CollectSource::MetaPage => {
            build_ad_rows(request, meta_ads::read_ads(extracted)?)
        }
        CollectSource::FacebookPage => {
            facebook_page::read_page_id(extracted).map(CollectedRows::MetaPage)
        }
        CollectSource::TiktokProfile => tiktok_profile::read_profile(extracted, &request.query)
            .map(|profile| CollectedRows::TiktokProfile(profile.map(Box::new))),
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
