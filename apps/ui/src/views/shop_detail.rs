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
use crate::views::shop_history::ShowHistoryChart;
use crate::views::shop_place::ShowBestSellers;

#[path = "shop_head.rs"]
mod shop_head;

use shop_head::ShowShopHead;
use shop_head::ShowShopStats;

const LINE: &str = "text-base leading-7 text-muted-foreground";

#[component]
pub fn ShowShopDetail(id: ReadSignal<String>) -> Element {
    let summary = use_api(move || {
        let path = format!("/shops/{id}");
        async move { fetch_json::<ShopSummary>(&path).await }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-6xl flex-col gap-6",
            ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Shops" }
            match &*summary.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    div {
                        h1 { class: "text-2xl font-bold tracking-tight text-foreground", "kilat does not have this shop" }
                        p { class: LINE, "The address can be wrong. Go back to all shops and search for its name." }
                    }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(shop)) => rsx! { ShowShopBody { key: "{shop.id}", shop: shop.clone() } },
            }
        }
    }
}

#[component]
fn ShowShopBody(shop: ShopSummary) -> Element {
    rsx! {
        ShowShopHead { shop: shop.clone() }
        ShowShopStats { shop: shop.clone() }
        div { class: "grid gap-8 lg:grid-cols-[minmax(0,1fr)_20rem] lg:items-start",
            div { class: "flex min-w-0 flex-col gap-8",
                ShowBestSellers { id: shop.id.clone() }
                if shop.ad_count.is_some() {
                    ShowShopAds { name: shop.name.clone() }
                }
                ShowHistoryChart { id: shop.id.clone() }
            }
            ShowShopAbout { shop }
        }
    }
}

#[component]
fn ShowShopAbout(shop: ShopSummary) -> Element {
    let text = shop.description.filter(|text| !text.trim().is_empty());
    rsx! {
        aside { class: "flex flex-col gap-3 rounded-2xl border border-border bg-card p-5 lg:sticky lg:top-6",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "About this shop" }
            if let Some(text) = text {
                p { class: "break-words text-[0.9375rem] leading-6 text-muted-foreground", "{text}" }
            } else {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "The shop does not give a description" }
            }
            a { class: "inline-flex min-h-11 items-center gap-2 text-[0.9375rem] font-semibold text-foreground hover:underline", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                span { class: "min-w-0 break-all", "Open {shop.domain}" }
                ShowIcon { name: IconName::ExternalLink, class: "size-4 shrink-0" }
            }
        }
    }
}
