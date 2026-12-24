use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::page_header::PageHeader;
use crate::views::ad_list::AdGrid;
use crate::views::home_parts::HomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::shop_card::ShopGrid;

pub fn build_niche_paths(name: &str) -> (String, String) {
    let niche = encode_query_value(name);
    (
        format!("/ads?niche={niche}&sort=running&per_page=8"),
        format!("/shops?niche={niche}&sort=ads&per_page=6"),
    )
}

#[component]
pub fn Niche(name: String) -> Element {
    let (ads_path, shops_path) = build_niche_paths(&name);
    let ads = use_api(move || {
        let path = ads_path.clone();
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let shops = use_api(move || {
        let path = shops_path.clone();
        async move { fetch_json::<Page<ShopSummary>>(&path).await }
    });
    rsx! {
        PageHeader { title: "{name}" }
        HomeSection { title: "Longest running ads", detail: "A long run is a good sign. The source shows no sales.", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
            match &*ads.read() {
                None => rsx! { LoadingRows {} },
                Some(Ok(page)) => rsx! { AdGrid { ads: page.data.clone() } },
                Some(Err(error)) => rsx! { ErrorText { error: error.clone() } },
            }
        }
        HomeSection { title: "Shops and their products", detail: "The shops with the most ads come first.", to: Route::Shops { list: ListQuery::default() }, link_label: "All shops",
            match &*shops.read() {
                None => rsx! { LoadingRows {} },
                Some(Ok(page)) => rsx! { ShopGrid { shops: page.data.clone() } },
                Some(Err(error)) => rsx! { ErrorText { error: error.clone() } },
            }
        }
    }
}

#[cfg(test)]
#[path = "niche_tests.rs"]
mod tests;
