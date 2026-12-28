use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::list_page::ListFilter;
use super::product_type::TypeMatcher;
use super::shop::Shop;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ShopSort {
    #[default]
    Recent,
    Products,
    Launches,
    Growth,
    Ads,
    Newest,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ShopProductSort {
    #[default]
    Rank,
    Newest,
    PriceHigh,
    PriceLow,
    Lower,
    Open,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShopFilter {
    pub list: ListFilter,
    pub country: Option<String>,
    pub sort: ShopSort,
    pub niche: Option<String>,
    pub opened_after: Option<DateTime<Utc>>,
    pub is_tracked_only: bool,
    pub hidden_domains: Vec<String>,
    pub fit: Option<TypeMatcher>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShopProductFilter {
    pub list: ListFilter,
    pub sort: ShopProductSort,
    pub since: Option<DateTime<Utc>>,
    pub has_all_colors: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ProductCard {
    pub id: Uuid,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_key: Option<String>,
    pub source_url: String,
    pub sales_rank: Option<i32>,
    pub launched_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ShopSummary {
    #[serde(flatten)]
    pub shop: Shop,
    pub launch_count: i64,
    pub ranked_count: i64,
    #[serde(default)]
    pub product_change: Option<i64>,
    #[serde(default)]
    pub ad_count: Option<i64>,
    #[serde(default)]
    pub age_days: Option<i64>,
    pub top_products: Vec<ProductCard>,
}
