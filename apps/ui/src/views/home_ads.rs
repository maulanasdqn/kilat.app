use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::FittingAd;
use crate::api::brand_types::FittingPage;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::route::Route;
use crate::views::ad_list::ShowAdCard;
use crate::views::ad_list::ShowAdGrid;
use crate::views::ad_words::format_ad_title;
use crate::views::ad_words::format_brand_days;
use crate::views::home_parts::ShowAdLine;
use crate::views::home_parts::ShowHomeSection;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::market_list::use_market_page;
use crate::views::setup::format_reason;
use crate::views::week_words::LONG_DAYS;

const HOME_ADS: usize = 3;

fn list_free_ads(items: Vec<FittingAd>, shown: &[String]) -> Vec<FittingAd> {
    let free = items.into_iter().filter(|row| !shown.contains(&row.ad.id));
    free.take(HOME_ADS).collect()
}

fn is_lasting(row: &FittingAd) -> bool {
    row.ad.days_running.is_some_and(|days| days >= LONG_DAYS)
}

#[component]
pub fn ShowHomeAds(shown: Vec<String>, is_quiet: bool) -> Element {
    let limit = HOME_ADS + shown.len();
    let page = use_api(move || async move {
        fetch_json::<FittingPage>(&format!("/brand/ads?limit={limit}")).await
    });
    let found = page.read().clone();
    let page = match found {
        None => return rsx! { ShowLoadingRows {} },
        Some(Err(error)) => return rsx! { ShowErrorText { error } },
        Some(Ok(page)) => page,
    };
    if page.items.is_empty() {
        return rsx! { ShowMarketAds {} };
    }
    let ads = list_free_ads(page.items, &shown);
    if ads.is_empty() {
        return rsx! {};
    }
    let list = ListQuery::default();
    if is_quiet && ads.iter().all(is_lasting) {
        return rsx! { ShowLastingAds { ads } };
    }
    rsx! {
        ShowHomeSection { title: "Ads for your brand", to: Route::Ads { list }, link_label: "All ads",
            ShowFittingGrid { ads }
        }
    }
}

#[component]
fn ShowLastingAds(ads: Vec<FittingAd>) -> Element {
    let market = use_market();
    rsx! {
        ShowHomeSection { title: "Ads that last", to: Route::Ads { list: ListQuery::default() }, link_label: "All ads",
            div { class: "flex flex-col gap-4",
                for row in ads {
                    ShowAdLine { key: "{row.ad.id}", to: Route::AdPage { id: row.ad.id.clone() }, title: format_ad_title(&row.ad),
                        detail: format_brand_days(&row.ad), place: market.find_far_place(&row.ad), ad: Some(row.ad.clone())
                    }
                }
            }
        }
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
