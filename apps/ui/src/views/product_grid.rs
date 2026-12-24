use dioxus::prelude::*;

use crate::api::types::Product;
use crate::ui::badge::Badge;
use crate::ui::badge::BadgeVariant;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::format::format_age;
use crate::views::format::format_date;
use crate::views::format::format_price;
use crate::views::format::format_sold_total;
use crate::views::format::format_source;
use crate::views::save_menu::SaveButton;

const DATE_LENGTH: usize = 10;

pub fn format_launch(launched_at: Option<&str>, age_days: Option<i64>) -> Option<String> {
    let day = launched_at?.get(..DATE_LENGTH)?;
    match age_days {
        Some(days) => Some(format!("Launched {day} · {} ago", format_age(days))),
        None => Some(format!("Launched {day}")),
    }
}

#[component]
pub fn ProductGrid(products: Vec<Product>, on_select: EventHandler<Product>) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-5",
            for product in products {
                ProductTile { key: "{product.id}", product, on_select }
            }
        }
    }
}

#[component]
fn ProductTile(product: Product, on_select: EventHandler<Product>) -> Element {
    let selected = product.clone();
    let launch = format_launch(product.launched_at.as_deref(), product.age_days);
    let shop = product.shop_name.clone().unwrap_or_default();
    let checked = format_date(&product.updated_at);
    rsx! {
        div { class: "motion-lift flex cursor-pointer flex-col overflow-hidden rounded-lg border border-border bg-card transition-colors hover:border-primary/40",
            onclick: move |_| on_select.call(selected.clone()),
            div { class: "relative aspect-square bg-muted",
                TileImage { image_url: product.image_source() }
                if let Some(days) = product.age_days {
                    span { class: "absolute left-2 top-2 rounded bg-background/85 px-1.5 py-0.5 text-[11px] font-medium text-foreground", "{format_age(days)}" }
                }
                div { class: "absolute right-2 top-2", SaveButton { draft: build_product_bookmark(&product) } }
            }
            div { class: "flex flex-1 flex-col gap-1.5 p-3",
                p { class: "line-clamp-2 text-sm font-medium text-foreground", title: "{product.title}", "{product.title}" }
                if !shop.is_empty() {
                    p { class: "truncate text-xs text-muted-foreground", "{shop}" }
                }
                div { class: "mt-auto flex items-center justify-between gap-2 pt-1",
                    span { class: "text-sm font-semibold text-foreground", "{format_price(product.price, &product.currency)}" }
                    Badge { variant: BadgeVariant::Secondary, "{format_source(&product.source)}" }
                }
                p { class: "text-xs text-muted-foreground", "{format_sold_total(product.sold_count)}" }
                if let Some(day) = checked {
                    p { class: "text-[11px] text-muted-foreground", "Checked on {day}" }
                }
                if let Some(text) = launch {
                    p { class: "truncate text-[11px] text-muted-foreground", "{text}" }
                }
            }
        }
    }
}

#[component]
fn TileImage(image_url: Option<String>) -> Element {
    match image_url {
        Some(url) => rsx! {
            img { class: "size-full object-cover", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
        },
        None => rsx! {
            div { class: "grid size-full place-items-center text-muted-foreground",
                Icon { name: IconName::ShoppingBag, class: "size-8" }
            }
        },
    }
}

#[cfg(test)]
#[path = "product_grid_tests.rs"]
mod tests;
