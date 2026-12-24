use std::collections::HashSet;

use serde::Serialize;
use uuid::Uuid;

use super::ad_fit::{build_draft_text, HiddenAd};
use super::brand_index::format_name_key;
use super::marketing::Ad;
use super::product_type::TypeMatcher;

const TOP_PLACES: usize = 10;
const MAX_OF_ONE_BRAND: usize = 2;
const TYPE_TIRED_AFTER: usize = 2;

#[derive(Debug, Clone, Default)]
pub struct BrandTaste {
    pub matcher: TypeMatcher,
    pub countries: Vec<String>,
    pub own_name: String,
    pub own_domain: Option<String>,
    pub rivals: Vec<String>,
    pub hidden: Vec<HiddenAd>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case", tag = "kind", content = "name")]
pub enum FitReason {
    Follows(String),
    Sells(String),
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct FittingAd {
    pub ad: Ad,
    pub reason: FitReason,
}

impl BrandTaste {
    pub fn is_own(&self, ad: &Ad) -> bool {
        let brand = format_name_key(ad.details.brand.as_deref().unwrap_or_default());
        let is_own_name = !brand.is_empty() && brand == format_name_key(&self.own_name);
        let is_own_domain = self.own_domain.is_some() && ad.landing_domain == self.own_domain;
        is_own_name || is_own_domain
    }

    fn is_shown(&self, ad: &Ad) -> bool {
        let details = &ad.details;
        let has_picture = details.image_url.is_some() || details.video_url.is_some();
        let has_text = details
            .body
            .as_deref()
            .is_some_and(|body| !body.trim().is_empty());
        let is_hidden = self.hidden.iter().any(|row| row.ad_id == ad.id);
        (has_picture || has_text) && !is_hidden && !self.is_own(ad)
    }

    fn find_reason(&self, ad: &Ad) -> Option<FitReason> {
        let brand = ad.details.brand.clone().unwrap_or_default();
        let key = format_name_key(&brand);
        if self.rivals.iter().any(|name| format_name_key(name) == key) {
            return Some(FitReason::Follows(brand));
        }
        let mut known = self.matcher.known.iter();
        let found = known.find(|name| ad.product_types.contains(name)).cloned();
        found
            .or_else(|| self.matcher.find_match(&build_draft_text(&ad.details)))
            .map(FitReason::Sells)
    }

    fn is_tired(&self, ad: &Ad, reason: &FitReason) -> bool {
        let FitReason::Sells(name) = reason else {
            return false;
        };
        let brand = format_name_key(ad.details.brand.as_deref().unwrap_or_default());
        let of_type = |row: &&HiddenAd| row.product_type.as_ref() == Some(name);
        let has_hidden_brand = self
            .hidden
            .iter()
            .any(|row| format_name_key(&row.brand) == brand);
        has_hidden_brand || self.hidden.iter().filter(of_type).count() >= TYPE_TIRED_AFTER
    }

    fn is_near(&self, ad: &Ad) -> bool {
        let mut codes = ad.details.countries.iter();
        self.countries.is_empty() || codes.any(|code| self.countries.contains(code))
    }
}

fn filter_brand_repeats(rows: Vec<FittingAd>) -> Vec<FittingAd> {
    let mut top: Vec<FittingAd> = Vec::new();
    let mut rest: Vec<FittingAd> = Vec::new();
    for row in rows {
        let brand = &row.ad.details.brand;
        let count = top.iter().filter(|old| old.ad.details.brand == *brand);
        if top.len() < TOP_PLACES && count.count() < MAX_OF_ONE_BRAND {
            top.push(row);
        } else {
            rest.push(row);
        }
    }
    if top.len() == TOP_PLACES {
        top.append(&mut rest);
    }
    top
}

pub fn build_fitting_ads(ads: Vec<Ad>, taste: &BrandTaste) -> Vec<FittingAd> {
    let mut known: HashSet<Uuid> = HashSet::new();
    let mut rows: Vec<FittingAd> = ads
        .into_iter()
        .filter(|ad| taste.is_shown(ad) && known.insert(ad.id))
        .filter_map(|ad| {
            taste
                .find_reason(&ad)
                .map(|reason| FittingAd { ad, reason })
        })
        .collect();
    rows.sort_by_key(|row| {
        let is_rival = matches!(row.reason, FitReason::Follows(_));
        let days = row.ad.days_running.unwrap_or_default();
        let is_tired = taste.is_tired(&row.ad, &row.reason);
        (
            is_tired,
            !is_rival,
            !taste.is_near(&row.ad),
            std::cmp::Reverse(days),
        )
    });
    filter_brand_repeats(rows)
}

pub fn build_rival_names(ads: &[FittingAd], taste: &BrandTaste, limit: usize) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in ads.iter().filter_map(|row| row.ad.details.brand.as_ref()) {
        let is_same = |old: &String| format_name_key(old) == format_name_key(name);
        let is_known = names.iter().any(is_same) || taste.rivals.iter().any(is_same);
        if names.len() < limit && !is_known {
            names.push(name.clone());
        }
    }
    names
}

#[cfg(test)]
#[path = "brand_taste_tests.rs"]
mod tests;
