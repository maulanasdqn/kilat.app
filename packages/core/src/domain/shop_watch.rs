use std::collections::HashSet;

use super::country::find_country;
use super::daily_search::WatchedBrand;
use super::meta_page::{build_page_topics, ShopPage};
use super::shop::{list_domain_forms, Shop};
use super::source_search::build_search_word;
use super::tiktok_profile::build_tiktok_topic;

pub const SHOP_AD_COUNTRY: &str = "US";

fn find_ad_country(shop: &Shop) -> String {
    let code = shop.details.country.as_deref().map(str::to_uppercase);
    let code = code.filter(|code| find_country(code).is_some());
    code.unwrap_or_else(|| SHOP_AD_COUNTRY.to_string())
}

fn has_real_name(shop: &Shop) -> bool {
    let name = shop.details.name.trim().to_lowercase();
    let forms = list_domain_forms(&shop.details.domain);
    !name.is_empty() && !forms.contains(&name)
}

pub fn build_shop_watch(shop: &Shop, page: &ShopPage) -> Option<WatchedBrand> {
    let country = find_ad_country(shop);
    let mut topics = build_page_topics(page, &country);
    let tiktok_handle = page.tiktok_handle.as_deref();
    topics.extend(tiktok_handle.and_then(build_tiktok_topic));
    let is_page_known = page.page_id.is_some();
    let name = shop.details.name.trim().to_string();
    let follows: Vec<String> = (!is_page_known && has_real_name(shop))
        .then_some(name)
        .into_iter()
        .collect();
    let has_search = !follows.is_empty() || !topics.is_empty();
    has_search.then(|| WatchedBrand {
        countries: vec![country],
        follows,
        topics,
        ..WatchedBrand::default()
    })
}

pub fn remove_shop_follows(brands: &mut [WatchedBrand], shop_names: &[String]) {
    let shop_words: HashSet<String> = shop_names
        .iter()
        .map(|name| build_search_word(name))
        .collect();
    for brand in brands {
        brand
            .follows
            .retain(|name| !shop_words.contains(&build_search_word(name)));
    }
}

#[cfg(test)]
#[path = "shop_watch_tests.rs"]
mod tests;
