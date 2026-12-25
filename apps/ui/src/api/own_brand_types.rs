use serde::Deserialize;

use crate::api::credit_types::PlanKind;
use crate::api::plan_types::PlanTime;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct OpenBrand {
    pub brand_name: Option<String>,
    pub brand_color: Option<String>,
    pub brand_count: usize,
    pub extra_brand_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OwnBrand {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub is_open: bool,
    pub waiting: i64,
    pub next_time: Option<PlanTime>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BrandOffer {
    pub currency: String,
    pub plan: PlanKind,
    pub cents: i64,
    pub credits: i64,
    pub brands: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OwnBrands {
    pub brands: Vec<OwnBrand>,
    pub credits_left: Option<i64>,
    pub can_add: bool,
    pub offer: Option<BrandOffer>,
}

impl OwnBrands {
    pub fn has_place(&self) -> bool {
        self.can_add || self.offer.is_some()
    }
}

#[cfg(test)]
#[path = "own_brand_types_tests.rs"]
mod tests;
