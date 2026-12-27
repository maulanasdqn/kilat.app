use serde::Deserialize;
use serde::Serialize;

use super::shop_figures::SiteStack;
use crate::api::media::find_image_source;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ProductCard {
    pub id: String,
    pub title: String,
    pub price: Option<i64>,
    pub currency: String,
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_key: Option<String>,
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
    #[serde(default)]
    pub product_change: Option<i64>,
    #[serde(default)]
    pub ad_count: Option<i64>,
    #[serde(default)]
    pub niches: Vec<String>,
    #[serde(default)]
    pub age_days: Option<i64>,
    #[serde(default)]
    pub is_tracked: bool,
    #[serde(default)]
    pub stack: Option<SiteStack>,
    pub top_products: Vec<ProductCard>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ShopSnapshot {
    pub product_count: Option<i64>,
    pub captured_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ShopRow {
    pub id: String,
    pub domain: String,
    #[serde(default)]
    pub is_tracked: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FollowAnswer {
    #[serde(default)]
    pub waiting_for: Option<String>,
    #[serde(default)]
    pub is_reading: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WishResult {
    pub followed: Vec<String>,
    pub waiting: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitingState {
    Email,
    Reading,
    Slow,
    Failed,
    NoAnswer,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WaitingShop {
    pub domain: String,
    pub name: String,
    pub state: WaitingState,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TrackShopRequest {
    pub domain: String,
}

impl WaitingState {
    pub fn is_reading(self) -> bool {
        matches!(self, Self::Reading | Self::Slow)
    }

    pub fn find_note(self) -> &'static str {
        match self {
            Self::Email => "Open the link in our email. Then kilat follows this shop",
            Self::Slow => {
                "This shop is slow to answer. We try again in a few minutes. You can close kilat"
            }
            _ => "kilat reads this shop now. About two minutes",
        }
    }
}

impl ProductCard {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}
