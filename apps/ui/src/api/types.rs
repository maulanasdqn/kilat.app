use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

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
    pub pagination: Pagination,
}

pub type JobPage = Page<Job>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Pagination {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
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
    pub shop_name: Option<String>,
    pub image_url: Option<String>,
    #[serde(default)]
    pub sales_rank: Option<i32>,
    #[serde(default)]
    pub launched_at: Option<String>,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProductCard {
    pub id: String,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub image_url: Option<String>,
    pub source_url: String,
    pub sales_rank: Option<i32>,
    pub launched_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ShopSummary {
    pub id: String,
    pub domain: String,
    pub name: String,
    pub currency: String,
    pub country: Option<String>,
    pub description: Option<String>,
    pub product_count: Option<i64>,
    pub ship_country_count: Option<i32>,
    pub updated_at: String,
    pub launch_count: i64,
    pub ranked_count: i64,
    pub product_change: i64,
    pub top_products: Vec<ProductCard>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ShopSnapshot {
    pub product_count: Option<i64>,
    pub captured_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProductSnapshot {
    pub price: Option<i64>,
    pub sold_count: Option<i64>,
    pub captured_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Ad {
    pub id: String,
    pub source: String,
    pub source_url: String,
    pub title: String,
    pub brand: Option<String>,
    pub body: Option<String>,
    pub landing_url: Option<String>,
    pub video_url: Option<String>,
    pub industry: Option<String>,
    pub created_at: String,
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
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct CollectResponse {
    pub job_id: String,
    pub products: Vec<Product>,
    pub ads: Vec<Ad>,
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
    pub memory_bytes: i64,
}
