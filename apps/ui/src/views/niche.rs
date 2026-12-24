use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::page_header::ShowPageHeader;
use crate::views::ad_list::ShowAdGrid;
use crate::views::home_parts::ShowHomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market_list::use_market_page;
use crate::views::paged_list::encode_query_value;
use crate::views::shop_card::ShowShopList;

pub fn build_niche_paths(name: &str) -> (String, String) {
    let niche = encode_query_value(name);
    (
        format!("/ads?niche={niche}&sort=running&per_page=8"),
        format!("/shops?niche={niche}&sort=ads&per_page=6"),
    )
}

#[component]
pub fn ShowNiche(name: String) -> Element {
    let (ads_path, shops_path) = build_niche_paths(&name);
    let ads = use_market_page::<Ad>(move || ads_path.clone());
    let shops = use_api(move || {
        let path = shops_path.clone();
        async move { fetch_json::<Page<ShopSummary>>(&path).await }
    });
    rsx! {
        ShowPageHeader { title: "{name}" }
        ShowHomeSection { title: "Longest running ads", detail: "A long run is a good sign. The source shows no sales.", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
            match &*ads.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Ok(page)) => rsx! { ShowAdGrid { ads: page.data.clone() } },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            }
        }
        ShowHomeSection { title: "Shops and their products", detail: "The shops with the most ads come first.", to: Route::Shops { list: ListQuery::default() }, link_label: "All shops",
            match &*shops.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Ok(page)) => rsx! { ShowShopList { shops: page.data.clone() } },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            }
        }
    }
}

#[cfg(test)]
#[path = "niche_tests.rs"]
mod tests;
