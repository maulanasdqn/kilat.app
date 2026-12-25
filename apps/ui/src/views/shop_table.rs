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

const SHOWN_PICTURES: usize = 3;
const SHOWN_NICHES: usize = 2;
const HEAD: &str = "px-4 py-3 text-left text-sm font-medium text-muted-foreground";
const CELL: &str = "px-4 py-4 align-top";
const SMALL: &str = "text-sm leading-5 text-muted-foreground";

#[component]
pub fn ShowShopTable(shops: Vec<ShopSummary>) -> Element {
    rsx! {
        div { class: "hidden overflow-hidden rounded-xl border border-border bg-card xl:block",
            table { class: "w-full table-fixed border-collapse",
                thead { class: "border-b border-border bg-muted/40",
                    tr {
                        ShowHeadCell { icon: IconName::Store, label: "Shop", width: "" }
                        ShowHeadCell { icon: IconName::Compass, label: "Niche", width: "w-[16%]" }
                        ShowHeadCell { icon: IconName::ShoppingBag, label: "Best sellers", width: "w-46 min-[1440px]:w-66" }
                        ShowHeadCell { icon: IconName::Activity, label: "New in 30 days", width: "w-40" }
                        ShowHeadCell { icon: IconName::Megaphone, label: "Ads", width: "w-26" }
                        th { class: "{HEAD} w-34", span { class: "sr-only", "Follow" } }
                    }
                }
                tbody { class: "motion-stagger divide-y divide-border",
                    for shop in shops {
                        ShowShopRow { key: "{shop.id}", shop }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowHeadCell(icon: IconName, label: &'static str, width: &'static str) -> Element {
    rsx! {
        th { class: "{HEAD} {width}",
            span { class: "inline-flex items-center gap-1.5",
                ShowIcon { name: icon, class: "size-3.5" }
                "{label}"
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
        tr { class: "group relative transition-colors hover:bg-muted/40",
            td { class: CELL, ShowShopCell { shop: shop.clone(), to } }
            td { class: CELL, ShowNicheChips { niches: shop.niches.clone() } }
            td { class: CELL, ShowBestSellers { products: shop.top_products.clone(), count: shop.product_count } }
            td { class: CELL, ShowLaunchCell { launches: shop.launch_count, change: shop.product_change } }
            td { class: CELL,
                if let Some(count) = shop.ad_count {
                    p { class: "text-base font-semibold tabular-nums text-foreground", {format_count(count)} }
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
    let country = find_country_name(&shop, &known);
    let first = shop.top_products.first().cloned();
    rsx! {
        div { class: "flex gap-3",
            div { class: "w-14 shrink-0",
                if let Some(product) = first {
                    ShowProductThumb { product }
                } else {
                    div { class: "grid aspect-[7/6] place-items-center rounded-lg bg-muted text-muted-foreground", ShowIcon { name: IconName::Store } }
                }
            }
            div { class: "min-w-0",
                Link { to, class: "line-clamp-2 break-words text-sm font-semibold text-foreground outline-none after:absolute after:inset-0 group-hover:underline", "{shop.name}" }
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
        p { class: "text-base font-semibold tabular-nums text-foreground", {format_limit_count(launches)} }
        if let Some(change) = change.filter(|change| *change != 0) {
            p { class: "text-sm leading-5 tabular-nums {change_look}", {format!("{change:+} since the first read")} }
        } else {
            p { class: SMALL, "products" }
        }
    }
}
