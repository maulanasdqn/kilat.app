use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::shop_ads::ShowShopAds;
use crate::views::shop_place::ShowBestSellers;
use crate::views::shop_place::PANEL;

#[path = "shop_page/chart.rs"]
mod chart;
#[path = "shop_page/head.rs"]
mod head;
#[path = "shop_page/menu.rs"]
mod menu;
#[path = "shop_page/trend.rs"]
mod trend;

use head::ShowShopFacts;
use head::ShowShopHead;
use menu::ShowShopMenu;
use trend::ShowProductTrend;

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
    rsx! {
        div { class: "mx-auto grid w-full max-w-[90rem] gap-6 lg:grid-cols-[15rem_minmax(0,1fr)] lg:items-start",
            ShowShopMenu { shop: shop.clone() }
            div { class: "flex min-w-0 flex-col gap-6",
                div { class: "lg:hidden", ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Shops" } }
                ShowShopHead { shop: shop.clone() }
                ShowShopFacts { shop: shop.clone() }
                div { class: "grid gap-6 xl:grid-cols-2",
                    ShowProductTrend { shop: shop.clone() }
                    if shop.ad_count.is_some_and(|count| count > 0) {
                        ShowShopAds { name: shop.name.clone() }
                    } else {
                        ShowNoAds {}
                    }
                }
                div { class: "grid gap-6 xl:grid-cols-[minmax(0,1fr)_20rem] xl:items-start",
                    ShowBestSellers { id: shop.id.clone() }
                    ShowShopAbout { shop }
                }
            }
        }
    }
}

#[component]
fn ShowNoAds() -> Element {
    rsx! {
        section { class: PANEL,
            div { class: "flex items-center gap-2 text-base font-semibold text-foreground",
                ShowIcon { name: IconName::Megaphone, class: "size-4 text-muted-foreground" }
                h2 { "Ads" }
            }
            div { class: "grid min-h-56 flex-1 place-items-center rounded-xl border border-dashed border-border px-6 text-center",
                div { class: "flex flex-col items-center gap-2",
                    ShowIcon { name: IconName::Megaphone, class: "size-6 text-muted-foreground" }
                    p { class: "text-sm font-semibold text-foreground", "kilat found no ad of this shop yet" }
                    p { class: "text-sm text-muted-foreground", "Its ads show here when kilat finds them" }
                }
            }
        }
    }
}

#[component]
fn ShowShopAbout(shop: ShopSummary) -> Element {
    let text = shop.description.filter(|text| !text.trim().is_empty());
    rsx! {
        aside { class: PANEL,
            div { class: "flex items-center gap-2 text-base font-semibold text-foreground",
                ShowIcon { name: IconName::Store, class: "size-4 text-muted-foreground" }
                h2 { "About this shop" }
            }
            p { class: "break-words text-sm leading-6 text-muted-foreground",
                {text.unwrap_or_else(|| "The shop does not give a description".to_string())}
            }
        }
    }
}
