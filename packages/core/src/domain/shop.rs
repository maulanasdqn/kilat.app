use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::site_stack::SiteStack;

const ZERO_DECIMAL_CURRENCIES: [&str; 6] = ["IDR", "JPY", "KRW", "VND", "CLP", "ISK"];
const CENT_DECIMALS: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ShopDraft {
    pub source: String,
    pub domain: String,
    pub name: String,
    pub currency: String,
    pub country: Option<String>,
    pub description: Option<String>,
    pub product_count: Option<i64>,
    pub ship_country_count: Option<i32>,
    #[serde(default)]
    pub niches: Vec<String>,
    #[serde(default)]
    pub opened_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub stack: Option<SiteStack>,
}

pub fn list_domain_forms(domain: &str) -> Vec<String> {
    let bare = domain.trim_start_matches("www.");
    vec![bare.to_string(), format!("www.{bare}")]
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Shop {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[serde(flatten)]
    pub details: ShopDraft,
    #[serde(default)]
    pub is_tracked: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ShopSnapshot {
    pub product_count: Option<i64>,
    pub captured_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopReader {
    pub catalog_id: Uuid,
    pub workspace_id: Uuid,
}

impl ShopReader {
    pub fn build_single(tenant_id: Uuid) -> Self {
        Self {
            catalog_id: tenant_id,
            workspace_id: tenant_id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopTracking {
    Tracked,
    Untracked,
}

impl ShopTracking {
    pub fn is_tracked(self) -> bool {
        self == Self::Tracked
    }
}

pub fn get_currency_decimals(currency: &str) -> u32 {
    if ZERO_DECIMAL_CURRENCIES.contains(&currency) {
        return 0;
    }
    CENT_DECIMALS
}
