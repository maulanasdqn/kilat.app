use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::ad_list::Advertiser;

#[derive(Debug, Clone, Deserialize)]
pub struct AdGroup {
    pub brand: Option<String>,
    pub landing_domain: Option<String>,
    pub ad_count: i64,
    pub video_count: i64,
    pub first_started_at: Option<DateTime<Utc>>,
    pub longest_days: Option<i64>,
    pub last_seen_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BrandShop {
    pub id: Uuid,
    pub domain: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum BrandKey {
    Shop(usize),
    Name(String),
}

pub struct BrandIndex {
    pub(super) groups: Vec<AdGroup>,
    pub(super) shops: Vec<BrandShop>,
    pub(super) shop_by_domain: HashMap<String, usize>,
    pub(super) shop_by_name: HashMap<String, usize>,
}

pub(crate) fn format_name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

fn build_name_map(shops: &[BrandShop]) -> HashMap<String, usize> {
    let mut found: HashMap<String, Vec<usize>> = HashMap::new();
    for (position, shop) in shops.iter().enumerate() {
        let name = format_name_key(&shop.name);
        found.entry(name).or_default().push(position);
    }
    let only = |(name, positions): (String, Vec<usize>)| match positions[..] {
        [position] => Some((name, position)),
        _ => None,
    };
    found.into_iter().filter_map(only).collect()
}

fn add_group(row: &mut Advertiser, group: &AdGroup) {
    row.ad_count += group.ad_count;
    row.video_count += group.video_count;
    row.longest_days = row.longest_days.max(group.longest_days);
    row.last_seen_at = row.last_seen_at.max(group.last_seen_at);
    let starts = [row.first_started_at, group.first_started_at];
    row.first_started_at = starts.into_iter().flatten().min();
    if row.landing_domain.is_none() {
        row.landing_domain.clone_from(&group.landing_domain);
    }
}

impl BrandIndex {
    pub fn new(groups: Vec<AdGroup>, shops: Vec<BrandShop>) -> Self {
        let domains = shops.iter().enumerate();
        Self {
            shop_by_domain: domains
                .map(|(position, shop)| (shop.domain.clone(), position))
                .collect(),
            shop_by_name: build_name_map(&shops),
            groups,
            shops,
        }
    }

    pub(super) fn find_landing_shop(&self, group: &AdGroup) -> Option<usize> {
        let domain = group.landing_domain.as_ref()?;
        self.shop_by_domain.get(domain).copied()
    }

    fn list_keys(&self, group: &AdGroup) -> Vec<BrandKey> {
        let landing = self.find_landing_shop(group);
        let name = group.brand.as_deref().map(format_name_key);
        let by_name = name.filter(|name| !name.is_empty()).and_then(|name| {
            match self.shop_by_name.get(&name) {
                Some(shop) if landing.is_none() => Some(BrandKey::Shop(*shop)),
                Some(_) => None,
                None => Some(BrandKey::Name(name)),
            }
        });
        landing
            .map(BrandKey::Shop)
            .into_iter()
            .chain(by_name)
            .collect()
    }

    pub fn count_shop_ads(&self) -> HashMap<Uuid, i64> {
        let mut totals = HashMap::new();
        for group in &self.groups {
            for key in self.list_keys(group) {
                if let BrandKey::Shop(position) = key {
                    *totals.entry(self.shops[position].id).or_default() += group.ad_count;
                }
            }
        }
        totals
    }

    fn build_row(&self, key: &BrandKey, group: &AdGroup) -> Option<Advertiser> {
        let shop = match key {
            BrandKey::Shop(position) => Some(&self.shops[*position]),
            BrandKey::Name(_) => None,
        };
        if shop.is_some_and(|shop| !self.shop_by_name.contains_key(&format_name_key(&shop.name))) {
            return None;
        }
        Some(Advertiser {
            brand: shop.map_or_else(
                || group.brand.clone().unwrap_or_default(),
                |shop| shop.name.clone(),
            ),
            ad_count: 0,
            video_count: 0,
            first_started_at: None,
            longest_days: None,
            landing_domain: shop.map(|shop| shop.domain.clone()),
            shop_id: shop.map(|shop| shop.id),
            last_seen_at: group.last_seen_at,
        })
    }

    pub fn build_advertisers(&self) -> Vec<Advertiser> {
        let mut rows: BTreeMap<BrandKey, Advertiser> = BTreeMap::new();
        for group in &self.groups {
            for key in self.list_keys(group) {
                if !rows.contains_key(&key) {
                    let Some(row) = self.build_row(&key, group) else {
                        continue;
                    };
                    rows.insert(key.clone(), row);
                }
                if let Some(row) = rows.get_mut(&key) {
                    add_group(row, group);
                }
            }
        }
        rows.into_values().collect()
    }
}

#[cfg(test)]
#[path = "brand_index_tests.rs"]
mod tests;
