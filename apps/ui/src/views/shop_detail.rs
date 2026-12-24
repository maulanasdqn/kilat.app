use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSnapshot;
use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::line_chart::ShowLineChart;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::format::format_age;
use crate::views::format::format_optional_count;
use crate::views::format::format_time;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_ads::ShowShopAds;
use crate::views::shop_card::ShowShopNumbers;
use crate::views::shop_products::ShowShopProducts;
use crate::views::shop_track::ShowTrackButton;

#[component]
pub fn ShowShopDetail(id: String) -> Element {
    let path = format!("/shops/{id}");
    let summary = use_api(move |connection| {
        let path = path.clone();
        async move { fetch_json::<ShopSummary>(ApiTarget::build_tenant_target(connection, &path)).await }
    });
    rsx! {
        div { class: "mb-4",
            Link { to: Route::Shops {}, class: "inline-flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground",
                ShowIcon { name: IconName::ArrowLeft }
                "Back to shops"
            }
        }
        match &*summary.read() {
            None => rsx! { ShowCard { ShowLoadingRows {} } },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(shop)) => rsx! {
                div { class: "flex flex-col gap-4 animate-in fade-in duration-300",
                    ShowShopHeader { shop: shop.clone() }
                    ShowShopNumbers { shop: shop.clone() }
                    ShowHistoryChart { id: shop.id.clone() }
                    if shop.ad_count > 0 {
                        ShowShopAds { domain: shop.domain.clone() }
                    }
                    ShowShopProducts { id: shop.id.clone() }
                }
            },
        }
    }
}

#[component]
fn ShowShopHeader(shop: ShopSummary) -> Element {
    let description = shop.description.clone().unwrap_or_default();
    let link = format!("https://{}", shop.domain);
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex flex-wrap items-center gap-2",
                h1 { class: "text-2xl font-semibold tracking-tight text-foreground", "{shop.name}" }
                ShowTrackButton { id: shop.id.clone(), is_tracked: shop.is_tracked }
                ShowSaveButton { draft: build_shop_bookmark(&shop) }
                if let Some(country) = shop.country.clone() {
                    ShowBadge { variant: BadgeVariant::Secondary, "{country}" }
                }
                ShowBadge { variant: BadgeVariant::Secondary, "{shop.currency}" }
                if let Some(count) = shop.ship_country_count {
                    ShowBadge { variant: BadgeVariant::Secondary, ShowIcon { name: IconName::Globe, class: "size-3" } "Ships to {count} countries" }
                }
            }
            a { class: "inline-flex w-fit cursor-pointer items-center gap-1 text-sm text-muted-foreground hover:text-primary", href: "{link}", target: "_blank", rel: "noopener noreferrer",
                "{shop.domain}"
                ShowIcon { name: IconName::ExternalLink, class: "size-3" }
            }
            if !description.is_empty() {
                p { class: "max-w-3xl text-sm text-muted-foreground", "{description}" }
            }
            div { class: "flex flex-wrap gap-1.5",
                for niche in shop.niches.clone() {
                    ShowBadge { key: "{niche}", variant: BadgeVariant::Secondary, "{niche}" }
                }
            }
            p { class: "text-xs text-muted-foreground",
                if let Some(days) = shop.age_days { "First product {format_age(days)} ago · " }
                "Last collection: {format_time(&shop.updated_at)}"
            }
        }
    }
}

#[component]
fn ShowHistoryChart(id: String) -> Element {
    let path = format!("/shops/{id}/history");
    let history = use_api(move |connection| {
        let path = path.clone();
        async move {
            fetch_json::<Vec<ShopSnapshot>>(ApiTarget::build_tenant_target(connection, &path)).await
        }
    });
    rsx! {
        ShowCard {
            ShowCardHeader {
                div {
                    h3 { class: "font-semibold", "Product count" }
                    p { class: "text-xs text-muted-foreground", "Each daily collection saves one point." }
                }
            }
            ShowCardContent {
                match &*history.read() {
                    None => rsx! { p { class: "text-sm text-muted-foreground", "Loading the history" } },
                    Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                    Some(Ok(snapshots)) => rsx! { ShowHistoryBody { snapshots: snapshots.clone() } },
                }
            }
        }
    }
}

#[component]
fn ShowHistoryBody(snapshots: Vec<ShopSnapshot>) -> Element {
    let values: Vec<i64> = snapshots
        .iter()
        .filter_map(|row| row.product_count)
        .collect();
    let first = snapshots
        .first()
        .map(|row| format_time(&row.captured_at))
        .unwrap_or_default();
    let last = snapshots.last().cloned();
    rsx! {
        ShowLineChart { values }
        div { class: "mt-2 flex justify-between text-xs text-muted-foreground",
            span { "{first}" }
            if let Some(row) = last {
                span { "{format_time(&row.captured_at)}: {format_optional_count(row.product_count)} products" }
            }
        }
    }
}
