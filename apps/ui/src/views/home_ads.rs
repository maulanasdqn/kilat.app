use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::FittingAd;
use crate::api::brand_types::FittingPage;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::route::Route;
use crate::views::ad_list::ShowAdCard;
use crate::views::ad_list::ShowAdGrid;
use crate::views::home_parts::ShowHomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market_list::use_market_page;
use crate::views::setup::format_reason;

const HOME_ADS: usize = 3;

#[component]
pub fn ShowHomeAds(#[props(default)] detail: String) -> Element {
    let page = use_api(|| async {
        fetch_json::<FittingPage>(&format!("/brand/ads?limit={HOME_ADS}")).await
    });
    let found = page.read().clone();
    match found {
        None => rsx! { ShowLoadingRows {} },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        Some(Ok(page)) if page.items.is_empty() => rsx! { ShowMarketAds {} },
        Some(Ok(page)) => rsx! {
            ShowHomeSection { title: "Ads for your brand", detail, to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
                ShowFittingGrid { ads: page.items }
            }
        },
    }
}

#[component]
pub fn ShowFittingGrid(ads: Vec<FittingAd>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-x-5 gap-y-9 sm:grid-cols-2 xl:grid-cols-3",
            for row in ads {
                ShowAdCard { key: "{row.ad.id}", reason: format_reason(&row.reason), ad: row.ad }
            }
        }
    }
}

#[component]
fn ShowMarketAds() -> Element {
    let page = use_market_page::<Ad>(|| format!("/ads?sort=running&per_page={HOME_ADS}"));
    let Some(Ok(page)) = page.read().clone() else {
        return rsx! {};
    };
    if page.data.is_empty() {
        return rsx! {};
    }
    rsx! {
        ShowHomeSection { title: "Longest running ads", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
            ShowAdGrid { ads: page.data }
        }
    }
}
