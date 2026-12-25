use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Utc};
use serde::Serialize;

use super::ad_opening::{find_ad_opening, AdOpening};
use super::brand_news::{get_rank, is_live, is_new};
use super::brand_taste::BrandTaste;
use super::key_words::list_word_pairs;
use super::marketing::Ad;
use super::post_check::list_words;

pub const LONG_DAYS: i64 = 60;
const SHOWN_ADS: usize = 3;
const MIN_GROUP: usize = 3;
const SHORTEST_WORD: usize = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct SharedWord {
    pub word: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct NewGroup {
    pub count: usize,
    pub word: Option<SharedWord>,
    pub ads: Vec<Ad>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct LongGroup {
    pub count: usize,
    pub ads: Vec<Ad>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct OpeningGroup {
    pub opening: AdOpening,
    pub count: usize,
    pub ads: Vec<Ad>,
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct RivalAds {
    pub live_count: usize,
    pub new: NewGroup,
    pub long: LongGroup,
    pub openings: Vec<OpeningGroup>,
}

type WordCounts = BTreeMap<String, (usize, String)>;

fn count_words(ads: &[&Ad]) -> WordCounts {
    let mut counts = WordCounts::new();
    for ad in ads {
        let body = ad.details.body.as_deref().unwrap_or_default();
        let brand = list_words(ad.details.brand.as_deref().unwrap_or_default());
        let mut known: HashSet<String> = HashSet::new();
        for (key, word) in list_word_pairs(&format!("{}\n{body}", ad.details.title)) {
            let is_long = word.chars().count() >= SHORTEST_WORD;
            let has_letters = word.chars().all(char::is_alphabetic);
            if is_long && has_letters && !brand.contains(&word) && known.insert(key.clone()) {
                let row = counts.entry(key).or_insert((0, word.clone()));
                row.0 += 1;
                if word.len() < row.1.len() {
                    row.1 = word;
                }
            }
        }
    }
    counts
}

fn find_shared_word(new: &[&Ad], old: &[&Ad]) -> Option<SharedWord> {
    if old.len() < MIN_GROUP {
        return None;
    }
    let old_counts = count_words(old);
    let is_rare = |key: &str| {
        let count = old_counts.get(key).map_or(0, |(count, _)| *count);
        count * 4 <= old.len()
    };
    let words = count_words(new).into_iter();
    let words = words
        .filter(|(key, (count, _))| *count >= MIN_GROUP && *count * 2 > new.len() && is_rare(key));
    let best = words.max_by_key(|(key, (count, _))| (*count, key.chars().count()));
    best.map(|(_, (count, word))| SharedWord { word, count })
}

fn build_opening(ads: &[&Ad], opening: AdOpening) -> Option<OpeningGroup> {
    let is_same = |ad: &&&Ad| find_ad_opening(&ad.details) == Some(opening);
    let same: Vec<&Ad> = ads.iter().filter(is_same).copied().collect();
    (same.len() >= MIN_GROUP).then(|| OpeningGroup {
        opening,
        count: same.len(),
        ads: select_ads(&same),
    })
}

fn list_openings(ads: &[&Ad]) -> Vec<OpeningGroup> {
    let rows = AdOpening::ALL.into_iter();
    let mut rows: Vec<OpeningGroup> = rows
        .filter_map(|opening| build_opening(ads, opening))
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.count));
    rows
}

fn select_ads(ads: &[&Ad]) -> Vec<Ad> {
    ads.iter().take(SHOWN_ADS).map(|ad| (*ad).clone()).collect()
}

pub fn build_rival_ads(ads: &[Ad], taste: &BrandTaste, now: DateTime<Utc>) -> RivalAds {
    let mut live: Vec<&Ad> = ads.iter().filter(|ad| is_live(ad)).collect();
    live.sort_by_key(|ad| std::cmp::Reverse(ad.days_running));
    let (mut new, old): (Vec<&Ad>, Vec<&Ad>) = ads.iter().partition(|ad| is_new(ad, now));
    new.sort_by_key(|ad| std::cmp::Reverse(get_rank(ad, taste)));
    let is_long = |ad: &&&Ad| ad.days_running.is_some_and(|days| days > LONG_DAYS);
    let long: Vec<&Ad> = live.iter().filter(is_long).copied().collect();
    RivalAds {
        live_count: live.len(),
        new: NewGroup {
            count: new.len(),
            word: find_shared_word(&new, &old),
            ads: select_ads(&new),
        },
        long: LongGroup {
            count: long.len(),
            ads: select_ads(&long),
        },
        openings: list_openings(&live),
    }
}

#[cfg(test)]
#[path = "rival_page_tests.rs"]
mod tests;
