use serde::Deserialize;

use crate::api::credit_types::PlanKind;
use crate::api::plan_types::PlanTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct BrandLimit {
    pub plan: PlanKind,
    pub brands: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostRight {
    AfterYes,
    #[default]
    #[serde(other)]
    Free,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct OpenBrand {
    pub brand_name: Option<String>,
    pub brand_color: Option<String>,
    pub brand_count: usize,
    pub extra_brand_id: Option<String>,
    pub is_waiting: bool,
    pub has_time_zone: bool,
    pub has_team_page: bool,
    pub post_right: PostRight,
    pub limit: Option<BrandLimit>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OwnBrand {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub is_open: bool,
    #[serde(default)]
    pub is_in_setup: bool,
    pub waiting: i64,
    pub planned: i64,
    pub next_time: Option<PlanTime>,
    #[serde(default)]
    pub wait: Option<BrandWait>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SharedCredits {
    pub brand_ids: Vec<String>,
    pub credits_left: i64,
    #[serde(default)]
    pub ended_plan: Option<PlanKind>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BrandWait {
    pub day: String,
    pub has_started: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ChoiceBrand {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub posts: i64,
    #[serde(default)]
    pub planned: i64,
    pub lost_plans: i64,
    pub is_chosen: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BrandChoice {
    pub plan: PlanKind,
    pub max: i64,
    pub last_day: Option<String>,
    pub old_plan: Option<PlanKind>,
    pub brands: Vec<ChoiceBrand>,
}

impl BrandChoice {
    pub fn find_first(&self) -> String {
        let chosen = self.brands.iter().find(|brand| brand.is_chosen);
        let first = chosen.or(self.brands.first());
        first.map(|brand| brand.id.clone()).unwrap_or_default()
    }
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
pub struct RemovedBrand {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub last_day: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OwnBrands {
    pub brands: Vec<OwnBrand>,
    pub removed: Vec<RemovedBrand>,
    pub can_remove: bool,
    pub last_day: String,
    pub credits_left: Option<i64>,
    #[serde(default)]
    pub shared_credits: Vec<SharedCredits>,
    pub can_add: bool,
    #[serde(default)]
    pub can_choose: bool,
    pub offer: Option<BrandOffer>,
    #[serde(default)]
    pub limit: Option<BrandLimit>,
}

impl OwnBrands {
    pub fn has_place(&self) -> bool {
        self.can_add || self.offer.is_some()
    }

    pub fn has_list(&self) -> bool {
        self.brands.len() > 1 || !self.removed.is_empty()
    }

    pub fn find_removable(&self, id: &str) -> Option<&OwnBrand> {
        let mut brands = self.brands.iter().filter(|_| self.can_remove);
        brands.find(|brand| brand.id == id)
    }

    pub fn find_removable_open(&self) -> Option<String> {
        let open = self.brands.iter().find(|brand| brand.is_open)?;
        Some(self.find_removable(&open.id)?.id.clone())
    }
}

#[cfg(test)]
#[path = "own_brand_types_tests.rs"]
mod tests;
