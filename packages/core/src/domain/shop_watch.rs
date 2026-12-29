use std::collections::HashSet;

use super::country::find_country;
use super::daily_search::WatchedBrand;
use super::shop::{list_domain_forms, Shop};
use super::source_search::build_search_word;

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

pub fn build_shop_watch(shop: &Shop) -> Option<WatchedBrand> {
    has_real_name(shop).then(|| WatchedBrand {
        countries: vec![find_ad_country(shop)],
        follows: vec![shop.details.name.trim().to_string()],
        ..WatchedBrand::default()
    })
}

pub fn remove_shop_follows(brands: &mut [WatchedBrand], shops: &[WatchedBrand]) {
    let follows = shops.iter().flat_map(|shop| shop.follows.iter());
    let shop_words: HashSet<String> = follows.map(|name| build_search_word(name)).collect();
    for brand in brands {
        brand
            .follows
            .retain(|name| !shop_words.contains(&build_search_word(name)));
    }
}

#[cfg(test)]
#[path = "shop_watch_tests.rs"]
mod tests;
