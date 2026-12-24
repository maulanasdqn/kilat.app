use std::collections::HashMap;

use chrono::Utc;
use uuid::Uuid;

use crate::domain::ad_fit::find_ad_types;
use crate::domain::ad_list::{build_landing_domain, count_running_days, AdFilter};
use crate::domain::marketing::{Ad, AdDraft};

fn build_version_key(ad: &Ad) -> [String; 4] {
    let details = &ad.details;
    let body = details.body.as_deref().unwrap_or_default().to_lowercase();
    let text = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let image = details.image_url.as_deref().unwrap_or_default();
    let picture = image.split('?').next().unwrap_or_default();
    let sign = [text.as_str(), picture, details.source_url.as_str()]
        .into_iter()
        .find(|sign| !sign.is_empty())
        .unwrap_or_default();
    [
        details.source.clone(),
        details.brand.clone().unwrap_or_default(),
        ad.landing_domain.clone().unwrap_or_default(),
        sign.to_string(),
    ]
}

fn add_version(card: &mut Ad, version: &Ad) {
    for country in &version.details.countries {
        if !card.details.countries.contains(country) {
            card.details.countries.push(country.clone());
        }
    }
    let starts = [card.details.started_at, version.details.started_at];
    card.details.started_at = starts.into_iter().flatten().min();
    card.last_seen_at = card.last_seen_at.max(version.last_seen_at);
    card.days_since_found = card.days_since_found.max(version.days_since_found);
    card.version_count += version.version_count;
    card.live_count += version.live_count;
    let last = card.last_seen_at.unwrap_or_else(Utc::now);
    card.days_running = count_running_days(card.details.started_at, last);
}

pub fn build_version_cards<'a>(ads: impl Iterator<Item = &'a Ad>) -> Vec<Ad> {
    let mut places: HashMap<[String; 4], usize> = HashMap::new();
    let mut cards: Vec<Ad> = Vec::new();
    for ad in ads {
        let place = *places.entry(build_version_key(ad)).or_insert(cards.len());
        match cards.get_mut(place) {
            Some(card) => add_version(card, ad),
            None => cards.push(ad.clone()),
        }
    }
    cards
}

pub fn is_age_match(ad: &Ad, filter: &AdFilter) -> bool {
    let days = ad.days_running.or(ad.days_since_found);
    filter.min_days.is_none_or(|least| days >= Some(least))
}

pub fn find_versions<'a>(ads: impl Iterator<Item = &'a Ad>, ad: &Ad) -> Vec<Ad> {
    let key = build_version_key(ad);
    ads.filter(|row| build_version_key(row) == key)
        .cloned()
        .collect()
}

pub fn build_ad_row(tenant_id: Uuid, draft: &AdDraft) -> Ad {
    Ad {
        id: Uuid::new_v4(),
        tenant_id,
        details: draft.clone(),
        product_types: find_ad_types(draft),
        landing_domain: draft.landing_url.as_deref().and_then(build_landing_domain),
        days_running: count_running_days(draft.started_at, Utc::now()),
        last_seen_at: Some(Utc::now()),
        days_since_seen: Some(0),
        shop_id: None,
        image_key: None,
        days_since_found: Some(0),
        version_count: 1,
        live_count: 1,
        is_stopped: false,
        created_at: Utc::now(),
    }
}
