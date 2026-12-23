use std::collections::HashMap;

use chrono::{DateTime, Utc};

const MAX_NICHES: usize = 3;

pub fn build_niches<'a>(product_types: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for name in product_types.map(str::trim).filter(|name| !name.is_empty()) {
        *counts.entry(name.to_string()).or_default() += 1;
    }
    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked
        .into_iter()
        .take(MAX_NICHES)
        .map(|(name, _)| name)
        .collect()
}

pub fn find_opened_at(launches: impl Iterator<Item = DateTime<Utc>>) -> Option<DateTime<Utc>> {
    launches.min()
}

#[cfg(test)]
#[path = "shop_profile_tests.rs"]
mod tests;
