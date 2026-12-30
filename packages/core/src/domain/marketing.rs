use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::product_colors::ProductColors;
use super::product_place::ProductMove;
use super::product_stock::{ProductStock, StockReturn};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProductDraft {
    pub source: String,
    pub source_url: String,
    pub title: String,
    pub price: Option<i64>,
    #[serde(default = "get_default_currency")]
    pub currency: String,
    pub sold_count: Option<i64>,
    pub rating: Option<f64>,
    pub shop_name: Option<String>,
    pub image_url: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub sales_rank: Option<i32>,
    #[serde(default)]
    pub launched_at: Option<DateTime<Utc>>,
    #[serde(flatten)]
    pub stock: ProductStock,
}

fn get_default_currency() -> String {
    "IDR".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Product {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub shop_id: Option<Uuid>,
    #[serde(flatten)]
    pub details: ProductDraft,
    #[serde(default)]
    pub age_days: Option<i64>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub place_move: Option<ProductMove>,
    #[serde(default)]
    pub was_price: Option<i64>,
    #[serde(default)]
    pub back: Option<StockReturn>,
    #[serde(flatten)]
    pub colors: ProductColors,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProductSnapshot {
    pub price: Option<i64>,
    pub sold_count: Option<i64>,
    pub sales_rank: Option<i32>,
    #[serde(default)]
    pub lowest_price: Option<i64>,
    pub captured_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AdDraft {
    pub source: String,
    pub source_url: String,
    pub title: String,
    pub brand: Option<String>,
    pub body: Option<String>,
    pub landing_url: Option<String>,
    pub video_url: Option<String>,
    pub industry: Option<String>,
    pub objective: Option<String>,
    pub like_count: Option<i64>,
    pub click_rate: Option<f64>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub call_to_action: Option<String>,
    #[serde(default)]
    pub last_shown_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub countries: Vec<String>,
}

impl AdDraft {
    pub fn build_empty(source: &str, source_url: &str) -> Self {
        Self {
            source: source.to_string(),
            source_url: source_url.to_string(),
            title: String::new(),
            brand: None,
            body: None,
            landing_url: None,
            video_url: None,
            industry: None,
            objective: None,
            like_count: None,
            click_rate: None,
            image_url: None,
            started_at: None,
            platforms: Vec::new(),
            call_to_action: None,
            last_shown_at: None,
            countries: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Ad {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[serde(flatten)]
    pub details: AdDraft,
    #[serde(default)]
    pub product_types: Vec<String>,
    #[serde(default)]
    pub landing_domain: Option<String>,
    #[serde(default)]
    pub days_running: Option<i64>,
    #[serde(default)]
    pub last_seen_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub days_since_seen: Option<i64>,
    #[serde(default)]
    pub shop_id: Option<Uuid>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub days_since_found: Option<i64>,
    #[serde(default = "get_one_version")]
    pub version_count: i64,
    #[serde(default)]
    pub live_count: i64,
    #[serde(default)]
    pub is_stopped: bool,
    pub created_at: DateTime<Utc>,
}

fn get_one_version() -> i64 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TechniqueDraft {
    pub hook: String,
    pub offer: String,
    pub call_to_action: String,
    pub format: String,
    pub emotion: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Technique {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub ad_id: Uuid,
    #[serde(flatten)]
    pub details: TechniqueDraft,
    pub created_at: DateTime<Utc>,
}
