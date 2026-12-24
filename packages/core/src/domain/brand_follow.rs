use serde::Serialize;
use uuid::Uuid;

use super::ad_list::Advertiser;
use super::brand_index::format_name_key;
use super::error::DomainError;
use super::shop_list::ShopSummary;

pub const MAX_FOLLOWS: usize = 20;
const MAX_BRAND_LENGTH: usize = 120;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BrandFollows {
    pub shop_ids: Vec<Uuid>,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum BrandScope {
    #[default]
    All,
    Only(BrandFollows),
    Except(BrandFollows),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct FollowedBrand {
    pub brand: String,
    pub shop_id: Option<Uuid>,
    pub landing_domain: Option<String>,
    pub ad_count: i64,
    pub longest_days: Option<i64>,
    pub launch_count: Option<i64>,
}

fn has_same_name(first: &str, second: &str) -> bool {
    format_name_key(first) == format_name_key(second)
}

impl BrandFollows {
    pub fn count(&self) -> usize {
        self.shop_ids.len() + self.names.len()
    }

    pub fn has_brand(&self, row: &Advertiser) -> bool {
        let has_shop = row.shop_id.is_some_and(|id| self.shop_ids.contains(&id));
        has_shop
            || self
                .names
                .iter()
                .any(|name| has_same_name(name, &row.brand))
    }
}

impl BrandScope {
    pub fn is_match(&self, row: &Advertiser) -> bool {
        match self {
            Self::All => true,
            Self::Only(follows) => follows.has_brand(row),
            Self::Except(follows) => !follows.has_brand(row),
        }
    }
}

pub fn validate_brand_name(name: &str) -> Result<String, DomainError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_BRAND_LENGTH {
        return Err(DomainError::InvalidInput(format!(
            "Write the name of the brand with 1 to {MAX_BRAND_LENGTH} characters."
        )));
    }
    Ok(name.to_string())
}

fn build_shop_row(summary: &ShopSummary, rows: &[Advertiser]) -> FollowedBrand {
    let id = summary.shop.id;
    let found = rows.iter().find(|row| row.shop_id == Some(id));
    FollowedBrand {
        brand: summary.shop.details.name.clone(),
        shop_id: Some(id),
        landing_domain: Some(summary.shop.details.domain.clone()),
        ad_count: summary.ad_count.unwrap_or_default(),
        longest_days: found.and_then(|row| row.longest_days),
        launch_count: Some(summary.launch_count),
    }
}

fn build_name_row(name: &str, rows: &[Advertiser]) -> FollowedBrand {
    let found = rows.iter().find(|row| has_same_name(&row.brand, name));
    FollowedBrand {
        brand: found.map_or_else(|| name.to_string(), |row| row.brand.clone()),
        shop_id: found.and_then(|row| row.shop_id),
        landing_domain: found.and_then(|row| row.landing_domain.clone()),
        ad_count: found.map_or(0, |row| row.ad_count),
        longest_days: found.and_then(|row| row.longest_days),
        launch_count: None,
    }
}

pub fn build_followed(
    shops: &[ShopSummary],
    names: &[String],
    rows: &[Advertiser],
) -> Vec<FollowedBrand> {
    let shop_rows = shops.iter().map(|shop| build_shop_row(shop, rows));
    let mut followed: Vec<FollowedBrand> = shop_rows.collect();
    for name in names {
        let row = build_name_row(name, rows);
        let is_new = row.shop_id.is_none() || followed.iter().all(|old| old.shop_id != row.shop_id);
        if is_new {
            followed.push(row);
        }
    }
    followed.sort_by_key(|row| (std::cmp::Reverse(row.ad_count), format_name_key(&row.brand)));
    followed
}

#[cfg(test)]
#[path = "brand_follow_tests.rs"]
mod tests;
