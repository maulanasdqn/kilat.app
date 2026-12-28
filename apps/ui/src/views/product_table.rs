use dioxus::prelude::*;

use crate::api::types::Product;
use crate::route::Route;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::format::format_source;
use crate::views::place_words::format_move;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_row_price;
use crate::views::product_words::format_sold;
use crate::views::product_words::format_versions;
use crate::views::save_menu::SaveLook;
use crate::views::save_menu::ShowSaveButton;
use crate::views::table_parts::ShowHeadCell;
use crate::views::table_parts::CELL;
use crate::views::table_parts::ROW_LINK;
use crate::views::table_parts::SMALL;
use crate::views::table_parts::STRONG;
use crate::views::table_parts::TABLE;
use crate::views::table_parts::TABLE_BODY;
use crate::views::table_parts::TABLE_FRAME;
use crate::views::table_parts::TABLE_HEAD;
use crate::views::table_parts::TABLE_ROW;

#[component]
pub fn ShowProductTable(products: Vec<Product>) -> Element {
    rsx! {
        div { class: TABLE_FRAME,
            table { class: TABLE,
                thead { class: TABLE_HEAD,
                    tr {
                        ShowHeadCell { label: "Product", width: "" }
                        ShowHeadCell { label: "Price", width: "w-36" }
                        ShowHeadCell { label: "Sales", width: "w-46" }
                        ShowHeadCell { label: "Launched", width: "w-46" }
                        th { class: "w-24", span { class: "sr-only", "Save" } }
                    }
                }
                tbody { class: TABLE_BODY,
                    for product in products {
                        ShowProductRow { key: "{product.id}", product }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowProductRow(product: Product) -> Element {
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    rsx! {
        tr { class: TABLE_ROW,
            td { class: CELL,
                div { class: "flex items-center gap-4",
                    div { class: "size-20 shrink-0 overflow-hidden rounded-xl bg-muted", ShowProductImage { product: product.clone() } }
                    div { class: "flex min-w-0 flex-col gap-1",
                        Link { to, class: ROW_LINK, "{product.title}" }
                        if let Some(name) = product.shop_name.clone() {
                            p { class: "{SMALL} truncate", "{name}" }
                        }
                        if let Some(versions) = format_versions(&product) {
                            p { class: SMALL, "{versions}" }
                        }
                    }
                }
            }
            td { class: CELL, ShowPriceCell { product: product.clone() } }
            td { class: CELL, ShowSalesCell { product: product.clone() } }
            td { class: CELL, ShowLaunchedCell { product: product.clone() } }
            td { class: CELL,
                div { class: "relative z-10", ShowSaveButton { draft: build_product_bookmark(&product), look: SaveLook::Icon } }
            }
        }
    }
}

#[component]
fn ShowPriceCell(product: Product) -> Element {
    if product.price.is_none() {
        return rsx! { p { class: SMALL, "–" } };
    }
    rsx! {
        p { class: STRONG, "{format_row_price(&product)}" }
        if product.was_price.is_some() {
            p { class: "{SMALL} line-through", "{format_price(product.was_price, &product.currency)}" }
        }
    }
}

#[component]
fn ShowSalesCell(product: Product) -> Element {
    if let Some(change) = product.place_move {
        return rsx! { p { class: "text-[0.9375rem] font-semibold leading-[1.375rem] text-warning", "{format_move(change)}" } };
    }
    if let Some(count) = product.sold_count {
        return rsx! { p { class: "text-[0.9375rem] font-semibold leading-[1.375rem] text-foreground", "{format_sold(Some(count))}" } };
    }
    if let Some(place) = product.sales_rank {
        return rsx! {
            p { class: STRONG, "#{place}" }
            p { class: SMALL, "in the best sellers of its shop" }
        };
    }
    rsx! { p { class: SMALL, "–" } }
}

#[component]
fn ShowLaunchedCell(product: Product) -> Element {
    let day = product.launched_at.as_deref().and_then(format_date);
    let age = product
        .age_days
        .map(|days| format!("{} ago", format_noun_count(days, "day")));
    let source = format_source(&product.source);
    rsx! {
        if let Some(day) = day {
            p { class: "text-[0.9375rem] font-medium leading-[1.375rem] text-foreground", "{day}" }
        }
        if let Some(age) = age {
            p { class: SMALL, "{age}" }
        }
        p { class: SMALL, "{source}" }
    }
}
