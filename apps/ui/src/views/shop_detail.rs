use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_figures::ShopFigures;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

#[path = "shop_page/about.rs"]
mod about;
#[path = "shop_page/ad_countries.rs"]
mod ad_countries;
#[path = "shop_page/ad_trend.rs"]
mod ad_trend;
#[path = "shop_page/carousel.rs"]
mod carousel;
#[path = "shop_page/chart.rs"]
mod chart;
#[path = "shop_page/head.rs"]
mod head;
#[path = "shop_page/menu.rs"]
mod menu;
#[path = "shop_page/metric.rs"]
mod metric;
#[path = "shop_page/products.rs"]
mod products;
#[path = "shop_page/sales/mod.rs"]
pub mod sales;
#[path = "shop_page/similar.rs"]
mod similar;
#[path = "shop_page/stack.rs"]
mod stack;
#[path = "shop_page/tiktok.rs"]
mod tiktok;
#[path = "shop_page/trend.rs"]
mod trend;
#[path = "shop_page/winners.rs"]
mod winners;

use about::ShowNoAds;
use about::ShowShopAbout;
use ad_trend::ShowAdTrend;
use head::ShowShopFacts;
use head::ShowShopHead;
use menu::ShowShopMenu;
use products::ShowProductTrack;
use similar::ShowSimilarShops;
use stack::ShowShopStack;
use tiktok::ShowShopTiktok;
use trend::ShowProductTrend;
use winners::ShowTopAds;

const LINE: &str = "text-base leading-7 text-muted-foreground";

#[component]
pub fn ShowShopDetail(id: ReadSignal<String>) -> Element {
    let summary = use_api(move || {
        let path = format!("/shops/{id}");
        async move { fetch_json::<ShopSummary>(&path).await }
    });
    let found = summary.read().clone();
    match &found {
        Some(Ok(shop)) => rsx! { ShowShopBody { key: "{shop.id}", shop: shop.clone() } },
        found => rsx! {
            div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
                ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Shops" }
                match found {
                    Some(Err(error)) if error.is_missing() => rsx! {
                        div {
                            h1 { class: "text-2xl font-bold tracking-tight text-foreground", "kilat does not have this shop" }
                            p { class: LINE, "The address can be wrong. Go back to all shops and search for its name." }
                        }
                    },
                    Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                    _ => rsx! { ShowLoadingRows {} },
                }
            }
        },
    }
}

#[component]
fn ShowShopBody(shop: ShopSummary) -> Element {
    let niche = shop.niches.first().cloned();
    let ads = shop.ad_count.unwrap_or_default();
    let path = format!("/shops/{}/figures", shop.id);
    let figures = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<ShopFigures>(&path).await }
    });
    let figures = figures.read().clone().and_then(Result::ok);
    rsx! {
        div { class: "mx-auto grid w-full gap-4 lg:grid-cols-[14rem_minmax(0,1fr)] lg:items-start",
            ShowShopMenu { shop: shop.clone() }
            div { class: "flex min-w-0 flex-col gap-4",
                div { class: "lg:hidden", ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Shops" } }
                ShowShopHead { shop: shop.clone() }
                ShowShopFacts { shop: shop.clone() }
                div { class: "grid gap-4 xl:grid-cols-2",
                    ShowProductTrend { shop: shop.clone(), figures: figures.clone() }
                    ShowAdTrend { figures: figures.clone() }
                }
                div { class: "grid gap-4 xl:grid-cols-[minmax(0,1fr)_20rem] xl:items-start",
                    ShowProductTrack { id: shop.id.clone() }
                    ShowShopStack { stack: shop.stack.clone() }
                }
                if ads > 0 {
                    ShowTopAds { name: shop.name.clone(), total: ads }
                } else {
                    ShowNoAds { shop: shop.clone() }
                }
                ShowShopTiktok { id: shop.id.clone() }
                div { class: "grid gap-4 xl:grid-cols-[minmax(0,1fr)_20rem] xl:items-start",
                    if let Some(niche) = niche {
                        ShowSimilarShops { id: shop.id.clone(), niche }
                    }
                    ShowShopAbout { shop: shop.clone(), prices: figures.and_then(|figures| figures.prices) }
                }
            }
        }
    }
}
