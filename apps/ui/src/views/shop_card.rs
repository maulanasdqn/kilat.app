use dioxus::prelude::*;

use crate::api::shop_types::ProductCard;
use crate::api::shop_types::ShopSummary;
use crate::route::Route;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::bookmark_drafts::build_shop_bookmark;
use crate::views::country_words::format_country_code;
use crate::views::format::format_age_words;
use crate::views::format::format_change;
use crate::views::format::format_count;
use crate::views::format::format_limit_count;
use crate::views::format::format_optional_count;
use crate::views::format::format_price;
use crate::views::market::use_market;
use crate::views::save_menu::ShowSaveButton;

pub fn get_change_class(change: i64) -> &'static str {
    match change {
        value if value > 0 => "text-success",
        value if value < 0 => "text-destructive",
        _ => "text-muted-foreground",
    }
}

#[component]
pub fn ShowShopGrid(
    shops: Vec<ShopSummary>,
    #[props(default)] on_niche: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3",
            for shop in shops {
                ShowShopCard { key: "{shop.id}", shop, on_niche }
            }
        }
    }
}

#[component]
fn ShowShopCard(shop: ShopSummary, on_niche: EventHandler<String>) -> Element {
    let to = Route::ShopDetail {
        id: shop.id.clone(),
    };
    let country = shop.country.clone().unwrap_or_default();
    let known = (use_market().known)();
    rsx! {
        div { class: "motion-lift relative flex flex-col gap-4 rounded-lg border border-border bg-card p-4 transition-colors focus-within:border-primary/60 hover:border-primary/40",
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    p { class: "flex items-center gap-1.5 truncate text-sm font-semibold text-foreground", title: "{shop.name}",
                        if shop.is_tracked {
                            ShowIcon { name: IconName::Bookmark, class: "size-3.5 fill-current text-primary" }
                        }
                        Link { to, class: "truncate outline-none after:absolute after:inset-0 after:rounded-lg", "{shop.name}" }
                    }
                    p { class: "truncate text-xs text-muted-foreground",
                        "{shop.domain}"
                    }
                    if let Some(days) = shop.age_days {
                        p { class: "text-xs text-muted-foreground", "Oldest product we read: {format_age_words(days)}" }
                    }
                }
                div { class: "relative z-10 shrink-0", ShowSaveButton { draft: build_shop_bookmark(&shop) } }
            }
            div { class: "flex flex-wrap items-center gap-1.5",
                if !country.is_empty() {
                    ShowBadge { variant: BadgeVariant::Secondary, "{format_country_code(&country, &known)}" }
                }
                ShowNicheTags { niches: shop.niches.clone(), on_niche }
            }
            ShowShopNumbers { shop: shop.clone() }
            ShowProductStrip { products: shop.top_products.clone() }
        }
    }
}

#[component]
pub fn ShowNicheTags(niches: Vec<String>, on_niche: EventHandler<String>) -> Element {
    if niches.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "relative z-10 flex w-fit flex-wrap gap-1.5",
            for niche in niches {
                button { key: "{niche}", class: "cursor-pointer rounded-full border border-border px-2 py-0.5 text-[11px] text-muted-foreground transition-colors hover:border-primary/50 hover:text-primary",
                    onclick: move |_| on_niche.call(niche.clone()),
                    "{niche}"
                }
            }
        }
    }
}

#[component]
pub fn ShowShopNumbers(shop: ShopSummary) -> Element {
    rsx! {
        div { class: "grid grid-cols-4 gap-2 rounded-md border border-border bg-background/40 p-3 text-xs",
            div {
                p { class: "text-muted-foreground", "Products" }
                p { class: "mt-1 text-base font-semibold tabular-nums text-foreground", "{format_optional_count(shop.product_count)}" }
            }
            div {
                p { class: "text-muted-foreground", "New 30d" }
                p { class: "mt-1 text-base font-semibold tabular-nums text-foreground", "{format_limit_count(shop.launch_count)}" }
            }
            div {
                p { class: "text-muted-foreground", "Change" }
                if let Some(change) = shop.product_change {
                    p { class: "mt-1 flex items-center gap-1 text-base font-semibold tabular-nums {get_change_class(change)}",
                        ShowIcon { name: IconName::TrendingUp, class: "size-3.5" }
                        "{format_change(change)}"
                    }
                } else {
                    ShowMissingNumber { text: "Not known yet" }
                }
            }
            div {
                p { class: "text-muted-foreground", "Ads" }
                if let Some(count) = shop.ad_count {
                    p { class: "mt-1 text-base font-semibold tabular-nums text-foreground", "{format_count(count)}" }
                } else {
                    ShowMissingNumber { text: "Not checked yet" }
                }
            }
        }
    }
}

#[component]
fn ShowMissingNumber(text: &'static str) -> Element {
    rsx! {
        p { class: "mt-1 text-xs leading-tight text-muted-foreground", "{text}" }
    }
}

#[component]
fn ShowProductStrip(products: Vec<ProductCard>) -> Element {
    if products.is_empty() {
        return rsx! { p { class: "text-xs text-muted-foreground", "No products yet." } };
    }
    rsx! {
        div { class: "grid grid-cols-4 gap-2",
            for product in products {
                div { key: "{product.id}", class: "min-w-0",
                    ShowProductThumb { product: product.clone() }
                    p { class: "mt-1 truncate text-[11px] tabular-nums text-muted-foreground", "{format_price(product.price, &product.currency)}" }
                }
            }
        }
    }
}

#[component]
fn ShowProductThumb(product: ProductCard) -> Element {
    let frame =
        "relative aspect-square w-full overflow-hidden rounded-md border border-border bg-muted";
    rsx! {
        div { class: frame, title: "{product.title}",
            if let Some(url) = product.image_source() {
                img { class: "size-full object-cover", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
            }
            if let Some(rank) = product.sales_rank {
                span { class: "absolute left-1 top-1 rounded bg-background/85 px-1 text-[10px] font-semibold text-primary", "#{rank}" }
            }
        }
    }
}
