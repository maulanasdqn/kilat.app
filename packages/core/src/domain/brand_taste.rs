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
    pub is_service: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case", tag = "kind", content = "name")]
pub enum FitReason {
    Follows(String),
    Sells(String),
    About(String),
}

#[derive(Debug, Clone, Serialize, utoipa::ToSchema)]
pub struct FittingAd {
    pub ad: Ad,
    pub reason: FitReason,
}

impl FittingAd {
    #[must_use]
    pub fn build_shown(self, is_service: bool) -> Self {
        match self.reason {
            FitReason::Sells(name) if is_service => Self {
                reason: FitReason::About(name),
                ..self
            },
            _ => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct RivalBrand {
    pub brand: String,
    pub product_type: String,
    pub ad_count: i64,
}

impl BrandTaste {
    pub fn is_own(&self, ad: &Ad) -> bool {
        let brand = format_name_key(ad.details.brand.as_deref().unwrap_or_default());
        let is_own_name = !brand.is_empty() && brand == format_name_key(&self.own_name);
        let is_own_domain = self.own_domain.is_some() && ad.landing_domain == self.own_domain;
        is_own_name || is_own_domain
    }

    pub fn is_rival(&self, brand: &str) -> bool {
        let key = format_name_key(brand);
        self.rivals.iter().any(|name| format_name_key(name) == key)
    }

    pub fn list_reasons(&self, ads: impl Iterator<Item = Ad>) -> Vec<FittingAd> {
        let mut known: HashSet<Uuid> = HashSet::new();
        ads.filter(|ad| self.is_shown(ad) && known.insert(ad.id))
            .filter_map(|ad| self.find_reason(&ad).map(|reason| FittingAd { ad, reason }))
            .collect()
    }

    fn is_shown(&self, ad: &Ad) -> bool {
        let details = &ad.details;
        let has_picture = details.image_url.is_some() || details.video_url.is_some();
        let has_text = details
            .body
            .as_deref()
            .is_some_and(|body| !body.trim().is_empty());
        let is_hidden = self.hidden.iter().any(|row| row.ad_id == ad.id);
        (has_picture || has_text) && !is_hidden && !self.is_own(ad) && !self.is_far(ad)
    }

    fn find_reason(&self, ad: &Ad) -> Option<FitReason> {
        let brand = ad.details.brand.clone().unwrap_or_default();
        if self.is_rival(&brand) {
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

    pub fn is_near(&self, ad: &Ad) -> bool {
        let mut codes = ad.details.countries.iter();
        self.countries.is_empty() || codes.any(|code| self.countries.contains(code))
    }

    pub fn is_close(&self, ad: &Ad) -> bool {
        let mut known = self.matcher.known.iter();
        known.any(|name| ad.product_types.contains(name))
            || self
                .matcher
                .find_match(&build_draft_text(&ad.details))
                .is_some()
    }

    pub fn is_visible(&self, ad: &Ad) -> bool {
        !ad.is_stopped && !self.hidden.iter().any(|row| row.ad_id == ad.id)
    }

    fn is_far(&self, ad: &Ad) -> bool {
        !ad.details.countries.is_empty() && !self.is_near(ad)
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

pub fn sort_fitting_ads(ads: Vec<Ad>, taste: &BrandTaste) -> Vec<FittingAd> {
    let mut rows = taste.list_reasons(ads.into_iter());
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
    rows
}

pub fn build_fitting_ads(ads: Vec<Ad>, taste: &BrandTaste) -> Vec<FittingAd> {
    filter_brand_repeats(sort_fitting_ads(ads, taste))
}

pub fn build_rivals(ads: &[FittingAd], taste: &BrandTaste, limit: usize) -> Vec<RivalBrand> {
    let mut rivals: Vec<RivalBrand> = Vec::new();
    for row in ads {
        let brand = row.ad.details.brand.clone().unwrap_or_default();
        let FitReason::Sells(product_type) = &row.reason else {
            continue;
        };
        let key = format_name_key(&brand);
        if let Some(known) = rivals
            .iter_mut()
            .find(|old| format_name_key(&old.brand) == key)
        {
            known.ad_count += 1;
            continue;
        }
        if rivals.len() < limit && !brand.is_empty() && !taste.is_rival(&brand) {
            rivals.push(RivalBrand {
                brand,
                product_type: product_type.clone(),
                ad_count: 1,
            });
        }
    }
    rivals
}

#[cfg(test)]
#[path = "brand_taste_tests.rs"]
mod tests;
