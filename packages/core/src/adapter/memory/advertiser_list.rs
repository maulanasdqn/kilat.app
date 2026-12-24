use std::collections::BTreeMap;

use chrono::{DateTime, Utc};

use crate::domain::ad_fit::has_fit;
use crate::domain::ad_list::{is_media_match, AdFilter, Advertiser};
use crate::domain::marketing::Ad;

pub fn is_in_countries(ad: &Ad, countries: &[String]) -> bool {
    let mut codes = countries.iter();
    countries.is_empty() || codes.any(|code| ad.details.countries.contains(code))
}

pub fn is_ad_match(ad: &Ad, filter: &AdFilter) -> bool {
    let details = &ad.details;
    let list = &filter.list;
    let is_domain_match = filter
        .domain
        .as_deref()
        .is_none_or(|domain| ad.landing_domain.as_deref() == Some(domain));
    let is_brand_match = filter
        .brand
        .as_deref()
        .is_none_or(|brand| details.brand.as_deref() == Some(brand));
    let is_shop_match = filter.shop_domains.as_deref().is_none_or(|domains| {
        let found = ad.landing_domain.as_ref();
        found.is_some_and(|domain| domains.contains(domain))
    });
    let landing = details.landing_url.as_deref();
    let is_product_match = filter
        .product
        .as_ref()
        .is_none_or(|product| product.is_match(landing));
    list.is_source_match(&details.source)
        && list.is_text_match(&[
            Some(&details.title),
            details.brand.as_deref(),
            details.body.as_deref(),
            ad.landing_domain.as_deref(),
        ])
        && is_media_match(filter.media, details.video_url.is_some())
        && is_domain_match
        && is_brand_match
        && is_shop_match
        && is_in_countries(ad, &filter.countries)
        && is_product_match
        && has_fit(filter, ad)
}

pub fn is_word_match(ad: &Ad, (filter, words): (&AdFilter, &[String])) -> bool {
    let mut any_text = filter.clone();
    any_text.list.search = None;
    let by_type = filter.list.find_search_type();
    let is_type = by_type.is_some_and(|name| ad.product_types.iter().any(|kind| kind == name));
    (is_type || words.contains(&filter.list.get_search_key())) && is_ad_match(ad, &any_text)
}

fn find_last_seen(ad: &Ad) -> DateTime<Utc> {
    ad.last_seen_at.unwrap_or(ad.created_at)
}

fn add_ad(advertiser: &mut Advertiser, ad: &Ad) {
    advertiser.ad_count += 1;
    advertiser.video_count += i64::from(ad.details.video_url.is_some());
    advertiser.last_seen_at = advertiser.last_seen_at.max(find_last_seen(ad));
    advertiser.longest_days = advertiser.longest_days.max(ad.days_running);
    if advertiser.landing_domain.is_none() {
        advertiser.landing_domain.clone_from(&ad.landing_domain);
    }
}

fn build_advertiser(brand: &str, ad: &Ad) -> Advertiser {
    Advertiser {
        brand: brand.to_string(),
        ad_count: 0,
        video_count: 0,
        first_started_at: ad.details.started_at,
        longest_days: None,
        landing_domain: None,
        shop_id: None,
        last_seen_at: find_last_seen(ad),
    }
}

pub fn build_advertisers<'a>(ads: impl Iterator<Item = &'a Ad>) -> Vec<Advertiser> {
    let mut groups: BTreeMap<String, Advertiser> = BTreeMap::new();
    for ad in ads {
        let Some(brand) = ad.details.brand.as_deref() else {
            continue;
        };
        let advertiser = groups
            .entry(brand.to_string())
            .or_insert_with(|| build_advertiser(brand, ad));
        add_ad(advertiser, ad);
    }
    let mut advertisers: Vec<Advertiser> = groups.into_values().collect();
    advertisers.sort_by_key(|row| std::cmp::Reverse(row.ad_count));
    advertisers
}
