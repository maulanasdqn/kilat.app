use std::cmp::Reverse;
use std::collections::BTreeMap;

pub fn build_top_niches(shop_niches: Vec<Vec<String>>, limit: usize) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for niche in shop_niches.into_iter().flatten() {
        *counts.entry(niche).or_default() += 1;
    }
    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|(_, count)| Reverse(*count));
    ranked
        .into_iter()
        .take(limit)
        .map(|(niche, _)| niche)
        .collect()
}

#[cfg(test)]
#[path = "niche_tests.rs"]
mod tests;
