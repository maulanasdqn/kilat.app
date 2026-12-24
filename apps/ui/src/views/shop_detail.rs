use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::dates::format_moment;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_ads::ShowShopAds;
use crate::views::shop_history::ShowHistoryChart;
use crate::views::shop_place::ShowBestSellers;
use crate::views::shop_track::ShowTrackButton;
use crate::views::shop_words::format_shop_line;

const LINE: &str = "text-base leading-7 text-muted-foreground";

#[component]
pub fn ShowShopDetail(id: ReadSignal<String>) -> Element {
    let summary = use_api(move || {
        let path = format!("/shops/{id}");
        async move { fetch_json::<ShopSummary>(&path).await }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-7",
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
        ShowBestSellers { id: shop.id.clone() }
        if shop.ad_count.is_some() {
            ShowShopAds { name: shop.name.clone() }
        }
        ShowHistoryChart { id: shop.id.clone() }
        ShowShopFacts { shop }
    }
}

#[component]
fn ShowShopHead(shop: ShopSummary) -> Element {
    let known = (use_market().known)();
    rsx! {
        div { class: "flex flex-col",
            h1 { class: "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{shop.name}" }
            if let Some(line) = format_shop_line(&shop, &known) {
                p { class: LINE, "{line}" }
            }
            if let Some(moment) = format_moment(&shop.updated_at) {
                p { class: LINE, "Read {moment}" }
            }
            div { class: "mt-4 flex flex-col gap-2",
                ShowTrackButton { id: shop.id.clone(), name: shop.name.clone(), is_tracked: shop.is_tracked, is_wide: true }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "See its new ads and new products on Home" }
            }
        }
    }
}

#[component]
fn ShowShopFacts(shop: ShopSummary) -> Element {
    let launches = Some(shop.launch_count).filter(|count| *count > 0);
    let countries = shop.ship_country_count.filter(|count| *count > 0);
    rsx! {
        section { class: "flex flex-col gap-2",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "About this shop" }
            if let Some(text) = shop.description.clone().filter(|text| !text.trim().is_empty()) {
                p { class: "break-words text-base leading-6 text-muted-foreground", "{text}" }
            }
            div { class: "divide-y divide-border",
                if let Some(count) = launches {
                    ShowShopFact { label: "New products in 30 days", value: format_limit_count(count) }
                }
                if let Some(count) = countries {
                    ShowShopFact { label: "Sends to", value: format_country_total(count) }
                }
                a { class: "flex min-h-12 items-center gap-2 text-base font-semibold text-foreground hover:underline", href: "https://{shop.domain}", target: "_blank", rel: "noopener noreferrer",
                    span { class: "min-w-0 break-words", "Open {shop.domain}" }
                    ShowIcon { name: IconName::ExternalLink, class: "size-4 shrink-0" }
                }
            }
            div { class: "sm:w-80", ShowSaveButton { draft: build_shop_bookmark(&shop), look: SaveLook::Wide } }
        }
    }
}

fn format_country_total(count: i32) -> String {
    if count == 1 {
        return "1 country".to_string();
    }
    format!("{} countries", format_count(i64::from(count)))
}

#[component]
fn ShowShopFact(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex min-h-12 items-center justify-between gap-4 text-base",
            span { class: "text-muted-foreground", "{label}" }
            span { class: "font-semibold text-foreground", "{value}" }
        }
    }
}
