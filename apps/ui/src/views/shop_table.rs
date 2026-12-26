use dioxus::prelude::*;

use crate::api::shop_types::ProductCard;
use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::format::format_noun_count;
use crate::views::market::use_market;
use crate::views::shop_card::ShowProductThumb;
use crate::views::shop_track::ShowTrackButton;
use crate::views::shop_words::find_country_name;
use crate::views::shop_words::format_first_capital;
use crate::views::shop_words::format_shop_age;
use crate::views::table_parts::ShowHeadCell;
use crate::views::table_parts::CELL;
use crate::views::table_parts::HEAD;
use crate::views::table_parts::ROW_LINK;
use crate::views::table_parts::SMALL;
use crate::views::table_parts::STRONG;
use crate::views::table_parts::TABLE;
use crate::views::table_parts::TABLE_BODY;
use crate::views::table_parts::TABLE_FRAME;
use crate::views::table_parts::TABLE_HEAD;
use crate::views::table_parts::TABLE_ROW;

const SHOWN_PICTURES: usize = 3;
const SHOWN_NICHES: usize = 2;

#[component]
pub fn ShowShopTable(shops: Vec<ShopSummary>) -> Element {
    rsx! {
        div { class: TABLE_FRAME,
            table { class: TABLE,
                thead { class: TABLE_HEAD,
                    tr {
                        ShowHeadCell { label: "Shop", width: "" }
                        ShowHeadCell { label: "Niche", width: "w-[16%]" }
                        ShowHeadCell { label: "Best sellers", width: "w-46 min-[1440px]:w-66" }
                        ShowHeadCell { label: "New in 30 days", width: "w-40" }
                        ShowHeadCell { label: "Ads", width: "w-26" }
                        th { class: "{HEAD} w-34", span { class: "sr-only", "Follow" } }
                    }
                }
                tbody { class: TABLE_BODY,
                    for shop in shops {
                        ShowShopRow { key: "{shop.id}", shop }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowShopRow(shop: ShopSummary) -> Element {
    let to = Route::ShopDetail {
        id: shop.id.clone(),
    };
    rsx! {
        tr { class: TABLE_ROW,
            td { class: CELL, ShowShopCell { shop: shop.clone(), to } }
            td { class: CELL, ShowNicheChips { niches: shop.niches.clone() } }
            td { class: CELL, ShowBestSellers { products: shop.top_products.clone(), count: shop.product_count } }
            td { class: CELL, ShowLaunchCell { launches: shop.launch_count, change: shop.product_change } }
            td { class: CELL,
                if let Some(count) = shop.ad_count {
                    p { class: STRONG, {format_count(count)} }
                    p { class: SMALL, "ads seen" }
                } else {
                    p { class: SMALL, "–" }
                }
            }
            td { class: "{CELL} text-right",
                div { class: "relative z-10 inline-flex", ShowTrackButton { id: shop.id.clone(), name: shop.name.clone(), is_tracked: shop.is_tracked } }
            }
        }
    }
}

#[component]
fn ShowShopCell(shop: ShopSummary, to: Route) -> Element {
    let known = (use_market().known)();
    let country = find_country_name(&shop, &known).map(|name| format_first_capital(&name));
    let first = shop.top_products.first().cloned();
    rsx! {
        div { class: "flex items-center gap-4",
            div { class: "w-14 shrink-0",
                if let Some(product) = first {
                    ShowProductThumb { product }
                } else {
                    div { class: "grid aspect-[7/6] place-items-center rounded-lg bg-muted text-muted-foreground", ShowIcon { name: IconName::Store } }
                }
            }
            div { class: "min-w-0",
                Link { to, class: ROW_LINK, "{shop.name}" }
                p { class: "{SMALL} truncate", "{shop.domain}" }
                if let Some(age) = shop.age_days.map(format_shop_age) {
                    p { class: SMALL, {format_first_capital(&age)} }
                }
                if let Some(country) = country {
                    p { class: SMALL, "{country}" }
                }
            }
        }
    }
}

#[component]
fn ShowNicheChips(niches: Vec<String>) -> Element {
    if niches.is_empty() {
        return rsx! { p { class: SMALL, "–" } };
    }
    rsx! {
        div { class: "flex flex-col items-start gap-1.5",
            for niche in niches.into_iter().take(SHOWN_NICHES) {
                span { key: "{niche}", class: "max-w-full truncate rounded-full border border-border bg-background px-2.5 py-1 text-sm font-medium text-foreground", "{niche}" }
            }
        }
    }
}

#[component]
fn ShowBestSellers(products: Vec<ProductCard>, count: Option<i64>) -> Element {
    rsx! {
        div { class: "flex gap-2",
            for product in products.into_iter().take(SHOWN_PICTURES) {
                div { key: "{product.id}", class: "w-[4.5rem] shrink-0 nth-3:hidden min-[1440px]:nth-3:block", ShowProductThumb { product } }
            }
        }
        if let Some(count) = count.filter(|count| *count > 0) {
            p { class: "{SMALL} mt-1.5", {format_noun_count(count, "product")} }
        }
    }
}

#[component]
fn ShowLaunchCell(launches: i64, change: Option<i64>) -> Element {
    let change_look = match change {
        Some(change) if change > 0 => "text-success",
        Some(change) if change < 0 => "text-destructive",
        _ => "text-muted-foreground",
    };
    rsx! {
        p { class: STRONG, {format_limit_count(launches)} }
        if let Some(change) = change.filter(|change| *change != 0) {
            p { class: "text-sm leading-5 tabular-nums {change_look}", {format!("{change:+} since the first read")} }
        } else {
            p { class: SMALL, "products" }
        }
    }
}
