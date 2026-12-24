use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::ShopSummary;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::card::ShowCard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::country_words::format_country_code;
use crate::views::dates::format_date;
use crate::views::format::format_age_words;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::save_menu::ShowSaveButton;
use crate::views::shop_ads::ShowShopAds;
use crate::views::shop_card::ShowShopNumbers;
use crate::views::shop_history::ShowHistoryChart;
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
                    ShowShopProducts { id: shop.id.clone() }
                    if shop.ad_count.is_some() {
                        ShowShopAds { domain: shop.domain.clone() }
                    }
                    ShowShopNumbers { shop: shop.clone() }
                    ShowHistoryChart { id: shop.id.clone() }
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
            h1 { class: "text-[28px] font-bold leading-9 tracking-tight text-foreground", "{shop.name}" }
            div { class: "flex gap-2",
                ShowTrackButton { id: shop.id.clone(), is_tracked: shop.is_tracked }
                ShowSaveButton { draft: build_shop_bookmark(&shop) }
            }
            div { class: "flex flex-wrap items-center gap-2",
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
