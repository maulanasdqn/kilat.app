use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ad_list::AdFilter;
use super::brand_index::format_name_key;
use super::marketing::{Ad, AdDraft};
use super::product_type::{build_search_phrase, find_types, TypeMatcher};
use super::text_fold::{build_search_text, fold_text};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct AdFit {
    pub types: Vec<String>,
    pub phrases: Vec<String>,
    pub brands: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiddenAd {
    pub ad_id: Uuid,
    pub brand: String,
    pub product_type: Option<String>,
}

impl AdFit {
    pub fn build_types(matcher: &TypeMatcher) -> Self {
        Self {
            types: matcher.known.clone(),
            phrases: matcher
                .custom
                .iter()
                .map(|name| fold_text(&build_search_phrase(name)))
                .collect(),
            brands: Vec::new(),
        }
    }

    pub fn build_brands(names: &[String]) -> Self {
        Self {
            brands: names.iter().map(|name| format_name_key(name)).collect(),
            ..Self::default()
        }
    }

    pub fn is_match(&self, ad: &Ad) -> bool {
        let brand = format_name_key(ad.details.brand.as_deref().unwrap_or_default());
        let text = build_search_text(&[Some(&build_draft_text(&ad.details))]);
        let is_type_match = ad
            .product_types
            .iter()
            .any(|name| self.types.contains(name));
        let mut phrases = self.phrases.iter();
        self.brands.contains(&brand) || is_type_match || phrases.any(|part| text.contains(part))
    }
}

pub fn build_draft_text(draft: &AdDraft) -> String {
    let parts = [
        Some(draft.title.as_str()),
        draft.brand.as_deref(),
        draft.body.as_deref(),
        draft.landing_url.as_deref(),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join("\n")
}

pub fn build_ad_text(draft: &AdDraft, landing_domain: Option<&str>) -> String {
    build_search_text(&[
        Some(&draft.title),
        draft.brand.as_deref(),
        draft.body.as_deref(),
        landing_domain,
    ])
}

pub fn find_ad_types(draft: &AdDraft) -> Vec<String> {
    let found = find_types(&build_draft_text(draft)).into_iter();
    found.map(str::to_string).collect()
}

pub fn has_fit(filter: &AdFilter, ad: &Ad) -> bool {
    filter.fit.as_ref().is_none_or(|fit| fit.is_match(ad))
}
