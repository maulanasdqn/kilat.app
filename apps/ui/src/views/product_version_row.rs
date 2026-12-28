use dioxus::prelude::*;

use crate::api::types::Product;
use crate::route::Route;
use crate::views::format::format_price;
use crate::views::product_grid::ShowProductImage;
use crate::views::product_words::format_version_label;

const TILE: &str =
    "flex flex-col gap-1 rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub fn ShowVersionRow(product: Product, others: Vec<Product>) -> Element {
    if others.is_empty() {
        return rsx! {};
    }
    let count = others.len() + 1;
    let has_more_prices = others.iter().any(|other| other.price != product.price);
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-lg font-bold leading-6 text-foreground", "Other versions" }
            ul { class: "grid grid-cols-4 gap-3 sm:grid-cols-5",
                for (index , other) in others.into_iter().enumerate() {
                    li { key: "{other.id}",
                        ShowVersionTile { label: format_version_label((&other, index + 2), count), product: other, has_price: has_more_prices }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowVersionTile(product: Product, label: String, has_price: bool) -> Element {
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    let look = if product.is_sold_out {
        "opacity-50"
    } else {
        ""
    };
    rsx! {
        Link { to, class: TILE, aria_label: "{label}",
            div { class: "aspect-square w-full overflow-hidden rounded-xl bg-muted {look}", ShowProductImage { product: product.clone() } }
            if product.is_sold_out {
                p { class: "text-sm leading-5 text-muted-foreground", "Sold out" }
            } else if has_price && product.price.is_some() {
                p { class: "text-sm leading-5 tabular-nums text-muted-foreground", "{format_price(product.price, &product.currency)}" }
            }
        }
    }
}
