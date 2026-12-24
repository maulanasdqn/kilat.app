use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSnapshot;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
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
use crate::views::country_words::format_country_code;
use crate::views::dates::format_date;
use crate::views::format::format_age_words;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_ads::ShowShopAds;
use crate::views::shop_card::ShowShopNumbers;
use crate::views::shop_products::ShowShopProducts;
use crate::views::shop_track::ShowTrackButton;

#[component]
pub fn ShowShopDetail(id: String) -> Element {
    let path = format!("/shops/{id}");
    let summary = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<ShopSummary>(&path).await }
    });
    rsx! {
        div { class: "mb-4",
            ShowBackLink { to: Route::Shops { list: ListQuery::default() }, label: "Back" }
        }
        match &*summary.read() {
            None => rsx! { ShowCard { ShowLoadingRows {} } },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(shop)) => rsx! {
                div { class: "flex flex-col gap-4 animate-in fade-in duration-300",
                    ShowShopHeader { shop: shop.clone() }
                    ShowShopNumbers { shop: shop.clone() }
                    ShowHistoryChart { id: shop.id.clone() }
                    if shop.ad_count.is_some() {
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
    let known = (use_market().known)();
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex flex-wrap items-center gap-2",
                h1 { class: "text-2xl font-semibold tracking-tight text-foreground", "{shop.name}" }
                ShowTrackButton { id: shop.id.clone(), is_tracked: shop.is_tracked }
                ShowSaveButton { draft: build_shop_bookmark(&shop) }
                if let Some(country) = shop.country.clone() {
                    ShowBadge { variant: BadgeVariant::Secondary, "{format_country_code(&country, &known)}" }
                }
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
                if let Some(days) = shop.age_days { "Oldest product we read: {format_age_words(days)} · " }
                if let Some(day) = format_date(&shop.updated_at) { "Last checked on {day}" }
            }
        }
    }
}

#[component]
fn ShowHistoryChart(id: String) -> Element {
    let path = format!("/shops/{id}/history");
    let history = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<ShopSnapshot>>(&path).await }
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
    let known: Vec<(i64, String)> = snapshots
        .iter()
        .filter_map(|row| Some((row.product_count?, row.captured_at.clone())))
        .collect();
    let values: Vec<i64> = known.iter().map(|(count, _)| *count).collect();
    let (Some(first), Some(last)) = (known.first(), known.last()) else {
        return rsx! { p { class: "text-sm text-muted-foreground", "Not checked yet" } };
    };
    let lowest = values.iter().copied().min().unwrap_or_default();
    rsx! {
        ShowLineChart { values }
        div { class: "mt-2 flex flex-wrap justify-between gap-x-4 gap-y-1 text-xs text-muted-foreground",
            span { "{format_chart_point(first)}" }
            if known.len() > 1 {
                span { "{format_chart_point(last)}" }
            }
        }
        if lowest > 0 {
            p { class: "mt-1 text-xs text-muted-foreground", "The line starts at {format_count(lowest)} products, not at 0." }
        }
    }
}

fn format_chart_point(point: &(i64, String)) -> String {
    let (count, captured_at) = point;
    let day = format_date(captured_at).unwrap_or_default();
    format!("{day}: {}", format_noun_count(*count, "product"))
}
