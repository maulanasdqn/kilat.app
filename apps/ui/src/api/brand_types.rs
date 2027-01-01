use crate::api::ad_types::Ad;
use crate::api::ad_types::Advertiser;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    #[default]
    Start,
    Check,
    Rivals,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandDetails {
    pub step: SetupStep,
    pub name: String,
    pub website: Option<String>,
    pub offer: String,
    pub buyers: String,
    pub language: Option<String>,
    pub tone: String,
    pub logo_url: Option<String>,
    pub colors: Vec<String>,
    pub product_types: Vec<String>,
    pub own_words: Vec<String>,
    pub left_out: Vec<String>,
    pub facts: BrandFacts,
    pub is_service: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandFacts {
    pub way_to_buy: String,
    pub price: String,
    pub others: Vec<String>,
    pub links: Vec<FactLink>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FactLink {
    pub fact: String,
    pub link: String,
}

impl BrandDetails {
    pub fn is_told(&self) -> bool {
        let has_brand = !matches!(self.step, SetupStep::Start);
        has_brand && self.website.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Language {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RivalBrand {
    pub brand: String,
    pub product_type: String,
    pub ad_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BrandSearch {
    pub product_type: String,
    pub country: Country,
    pub is_running: bool,
}

#[derive(Serialize)]
pub struct SiteRequest {
    pub address: String,
}

#[derive(Serialize)]
pub struct ToldRequest {
    pub name: String,
    pub offer: String,
    pub way_to_buy: String,
}

#[derive(Serialize)]
pub struct HideRequest {
    pub ad_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "name")]
pub enum FitReason {
    Follows(String),
    Sells(String),
    About(String),
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FittingAd {
    pub ad: Ad,
    pub reason: FitReason,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FittingPage {
    pub total: usize,
    pub items: Vec<FittingAd>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BrandNews {
    pub brand: String,
    pub state: NewsState,
    pub ad_count: i64,
    #[serde(default)]
    pub live_count: i64,
    pub ad: Option<Ad>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NewsState {
    New,
    Looking,
    Quiet,
    Waiting,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BrandsWeek {
    pub looked_at: Option<String>,
    pub rows: Vec<BrandNews>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProductsWeek {
    pub looked_at: Option<String>,
    pub product_type: Option<String>,
    pub total: i64,
    pub items: Vec<FittingAd>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Week {
    pub is_looking: bool,
    pub failed_since: Option<String>,
    pub brands: BrandsWeek,
    pub products: ProductsWeek,
    #[serde(default = "get_open_ads")]
    pub has_open_ads: bool,
}

const fn get_open_ads() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SiteRead {
    pub address: String,
    pub is_running: bool,
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Brand {
    #[serde(flatten)]
    pub details: BrandDetails,
    pub countries: Vec<Country>,
    #[serde(default)]
    pub ship_countries: Vec<String>,
    pub site_read: Option<SiteRead>,
    #[serde(default)]
    pub wanted_language: Option<Language>,
    #[serde(default)]
    pub open_facts: Vec<String>,
}

#[derive(Serialize)]
pub struct CountriesRequest {
    pub countries: Vec<String>,
}

#[derive(Serialize)]
pub struct LanguageRequest {
    pub language: String,
}

#[derive(Serialize)]
pub struct BrandRequest {
    pub brand: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FollowedBrand {
    pub brand: String,
    pub shop_id: Option<String>,
    pub landing_domain: Option<String>,
    pub ad_count: i64,
    pub longest_days: Option<i64>,
    pub launch_count: Option<i64>,
}

impl From<Advertiser> for FollowedBrand {
    fn from(row: Advertiser) -> Self {
        Self {
            brand: row.brand,
            shop_id: row.shop_id,
            landing_domain: row.landing_domain,
            ad_count: row.ad_count,
            longest_days: row.longest_days,
            launch_count: None,
        }
    }
}
