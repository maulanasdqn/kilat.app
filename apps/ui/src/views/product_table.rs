use dioxus::prelude::*;

use crate::api::types::Product;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::format::format_source;
use crate::views::place_words::format_move;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_sold;
use crate::views::save_menu::ShowSaveButton;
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

#[component]
pub fn ShowProductTable(products: Vec<Product>) -> Element {
    rsx! {
        div { class: TABLE_FRAME,
            table { class: TABLE,
                thead { class: TABLE_HEAD,
                    tr {
                        ShowHeadCell { icon: IconName::ShoppingBag, label: "Product", width: "" }
                        ShowHeadCell { icon: IconName::Store, label: "Price", width: "w-40" }
                        ShowHeadCell { icon: IconName::BarChart, label: "Sales", width: "w-56" }
                        ShowHeadCell { icon: IconName::Calendar, label: "Launched", width: "w-40" }
                        ShowHeadCell { icon: IconName::Globe, label: "Source", width: "w-32" }
                        th { class: "{HEAD} w-28", span { class: "sr-only", "Save" } }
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
                div { class: "flex gap-3",
                    div { class: "size-14 shrink-0 overflow-hidden rounded-lg bg-muted", ShowProductImage { product: product.clone() } }
                    div { class: "min-w-0",
                        Link { to, class: ROW_LINK, "{product.title}" }
                        if let Some(name) = product.shop_name.clone() {
                            p { class: "{SMALL} truncate", "{name}" }
                        }
                    }
                }
            }
            td { class: CELL, ShowPriceCell { product: product.clone() } }
            td { class: CELL, ShowSalesCell { product: product.clone() } }
            td { class: CELL, ShowLaunchedCell { product: product.clone() } }
            td { class: CELL, p { class: SMALL, "{format_source(&product.source)}" } }
            td { class: "{CELL} text-right",
                div { class: "relative z-10 inline-flex", ShowSaveButton { draft: build_product_bookmark(&product) } }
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
        p { class: STRONG, "{format_price(product.price, &product.currency)}" }
        if product.was_price.is_some() {
            p { class: "{SMALL} line-through", "{format_price(product.was_price, &product.currency)}" }
        }
    }
}

#[component]
fn ShowSalesCell(product: Product) -> Element {
    if let Some(change) = product.place_move {
        return rsx! { p { class: "text-sm font-semibold leading-5 text-warning", "{format_move(change)}" } };
    }
    if let Some(count) = product.sold_count {
        return rsx! { p { class: "text-sm font-semibold leading-5 text-foreground", "{format_sold(Some(count))}" } };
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
    let Some(day) = day else {
        return rsx! { p { class: SMALL, "–" } };
    };
    rsx! {
        p { class: "text-sm font-medium leading-5 text-foreground", "{day}" }
        if let Some(age) = age {
            p { class: SMALL, "{age}" }
        }
    }
}
