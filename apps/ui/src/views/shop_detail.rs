use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

#[path = "shop_page/carousel.rs"]
mod carousel;
#[path = "shop_page/chart.rs"]
mod chart;
#[path = "shop_page/head.rs"]
mod head;
#[path = "shop_page/menu.rs"]
mod menu;
#[path = "shop_page/products.rs"]
mod products;
#[path = "shop_page/similar.rs"]
mod similar;
#[path = "shop_page/trend.rs"]
mod trend;
#[path = "shop_page/winners.rs"]
mod winners;

use carousel::ShowPanelTitle;
use carousel::PANEL;
use head::ShowShopFacts;
use head::ShowShopHead;
use menu::ShowShopMenu;
use products::ShowProductTrack;
use similar::ShowSimilarShops;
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
    rsx! {
        div { class: "mx-auto grid w-full gap-4 lg:grid-cols-[14rem_minmax(0,1fr)] lg:items-start",
            ShowShopMenu { shop: shop.clone() }
            div { class: "flex min-w-0 flex-col gap-4",
                div { class: "lg:hidden", ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Shops" } }
                ShowShopHead { shop: shop.clone() }
                ShowShopFacts { shop: shop.clone() }
                div { class: "grid gap-4 xl:grid-cols-[minmax(0,2fr)_minmax(0,1fr)] xl:items-stretch",
                    ShowProductTrend { shop: shop.clone() }
                    ShowShopAbout { shop: shop.clone() }
                }
                ShowProductTrack { id: shop.id.clone(), total: shop.product_count }
                if ads > 0 {
                    ShowTopAds { name: shop.name.clone(), total: ads }
                } else {
                    ShowNoAds {}
                }
                if let Some(niche) = niche {
                    ShowSimilarShops { id: shop.id.clone(), niche }
                }
            }
        }
    }
}

#[component]
fn ShowNoAds() -> Element {
    rsx! {
        section { class: PANEL,
            ShowPanelTitle { icon: IconName::Megaphone, title: "Top ads" }
            div { class: "grid min-h-40 place-items-center rounded-xl border border-dashed border-border px-6 text-center",
                div { class: "flex flex-col items-center gap-1.5",
                    ShowIcon { name: IconName::Megaphone, class: "size-5 text-muted-foreground" }
                    p { class: "text-[0.8125rem] font-medium text-foreground", "kilat found no ad of this shop yet" }
                    p { class: "text-xs text-muted-foreground", "Its ads show here when kilat finds them" }
                }
            }
        }
    }
}

#[component]
fn ShowShopAbout(shop: ShopSummary) -> Element {
    let text = shop
        .description
        .clone()
        .filter(|text| !text.trim().is_empty());
    rsx! {
        aside { class: PANEL,
            ShowPanelTitle { icon: IconName::Store, title: "About this shop" }
            p { class: "line-clamp-6 break-words text-[0.8125rem] leading-5 text-muted-foreground",
                {text.unwrap_or_else(|| "The shop does not give a description".to_string())}
            }
            dl { class: "mt-auto divide-y divide-border text-[0.8125rem]",
                if let Some(count) = shop.product_count {
                    ShowAboutRow { label: "Products", value: format_count(count) }
                }
                ShowAboutRow { label: "New in 30 days", value: format_limit_count(shop.launch_count) }
                if let Some(count) = shop.ship_country_count.filter(|count| *count > 0) {
                    ShowAboutRow { label: "Sends to", value: format!("{} countries", format_count(i64::from(count))) }
                }
            }
            a { class: "inline-flex h-8 w-fit items-center gap-1.5 rounded-full border border-border px-3 text-xs font-medium text-foreground hover:bg-muted", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                "Open {shop.domain}"
                ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
            }
        }
    }
}

#[component]
fn ShowAboutRow(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex h-9 items-center justify-between gap-3",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "font-medium tabular-nums text-foreground", "{value}" }
        }
    }
}
