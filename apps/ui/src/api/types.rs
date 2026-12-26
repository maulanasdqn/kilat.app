use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

use crate::api::look_types::SearchState;
use crate::api::media::find_image_source;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Job {
    pub id: String,
    pub status: String,
    pub priority: i32,
    pub request: JobRequest,
    pub result: Option<ScrapeResult>,
    pub profile_name: Option<String>,
    pub attempts: i32,
    pub max_retries: i32,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct JobRequest {
    pub url: String,
    #[serde(default)]
    pub screenshot: bool,
    pub wait_for_api: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ScrapeResult {
    pub final_url: String,
    pub http_status: i32,
    pub html_length: i64,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub extracted: Value,
    pub screenshot_base64: Option<String>,
    pub blocked: bool,
    pub elapsed_ms: i64,
    pub attempts: i32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Page<T> {
    pub data: Vec<T>,
    pub meta: Pagination,
}

pub type JobPage = Page<Job>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub per_page: i64,
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub total_pages: i64,
    #[serde(default)]
    pub has_next: bool,
    #[serde(default)]
    pub has_prev: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Product {
    pub id: String,
    pub source: String,
    pub source_url: String,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub sold_count: Option<i64>,
    pub rating: Option<f64>,
    #[serde(default)]
    pub shop_id: Option<String>,
    pub shop_name: Option<String>,
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub sales_rank: Option<i32>,
    #[serde(default)]
    pub launched_at: Option<String>,
    #[serde(default)]
    pub age_days: Option<i64>,
    #[serde(default)]
    pub place_move: Option<PlaceMove>,
    #[serde(default)]
    pub was_price: Option<i64>,
    pub updated_at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlaceMove {
    Climbed { from: i32, to: i32 },
    New { place: i32 },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RecentPlaces {
    pub place: i32,
    pub first_place: i32,
    pub since: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OldPrice {
    pub price: i64,
    pub until: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RecentSales {
    pub count: i64,
    pub since: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProductDetail {
    #[serde(flatten)]
    pub product: Product,
    pub old_price: Option<OldPrice>,
    pub recent_sales: Option<RecentSales>,
    #[serde(default)]
    pub recent_places: Option<RecentPlaces>,
    pub shop_product_count: Option<i64>,
    pub ad_count: i64,
    pub longest_ad_days: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Usage {
    pub total_bytes: i64,
    pub period_start: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CollectRequest {
    pub source: String,
    pub query: String,
    pub country: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CollectView {
    pub source: String,
    pub query: String,
    pub state: SearchState,
    pub row_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScrapeRequest {
    pub url: String,
    pub screenshot: bool,
    pub include_html: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Tenant {
    pub id: String,
    pub email: String,
    pub api_key: String,
    pub plan: String,
    pub active: bool,
    pub rate_limit_rpm: i32,
    pub concurrent_limit: i32,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreateTenantRequest {
    pub email: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct QueueStats {
    pub pending: i64,
    pub processing: i64,
    pub scheduled: i64,
    pub dead: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CacheStats {
    pub keys: i64,
    pub size_bytes: i64,
}

impl Product {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}

#[cfg(test)]
#[path = "page_contract_tests.rs"]
mod page_contract_tests;
