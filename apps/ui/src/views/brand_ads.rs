use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::FittingAd;
use crate::api::brand_types::FittingPage;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::views::country_words::format_countries;
use crate::views::home_ads::ShowFittingGrid;
use crate::views::market::use_market;

const BRAND_ADS: usize = 6;
const TITLE: &str = "text-lg font-bold text-foreground";

pub fn use_brand_ads() -> Memo<Vec<FittingAd>> {
    let page = use_api(|| async {
        fetch_json::<FittingPage>(&format!("/brand/ads?limit={BRAND_ADS}")).await
    });
    use_memo(move || {
        let page = page.read();
        let found = page.as_ref().and_then(|answer| answer.as_ref().ok());
        found.map(|page| page.items.clone()).unwrap_or_default()
    })
}

pub fn filter_other_ads(ads: Vec<Ad>, brand_ads: &[FittingAd]) -> Vec<Ad> {
    let is_other = |ad: &Ad| brand_ads.iter().all(|row| row.ad.id != ad.id);
    ads.into_iter().filter(is_other).collect()
}

#[component]
pub fn ShowBrandAds(ads: Vec<FittingAd>) -> Element {
    let chosen = use_market().list_chosen();
    let place = if chosen.is_empty() {
        "More ads".to_string()
    } else {
        format!("More ads in {}", format_countries(&chosen))
    };
    rsx! {
        h2 { class: TITLE, "Ads for your brand" }
        ShowFittingGrid { ads }
        h2 { class: "mt-4 {TITLE}", "{place}" }
    }
}

#[cfg(test)]
#[path = "brand_ads_tests.rs"]
mod tests;
