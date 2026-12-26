use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::route::Route;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::place_words::format_move;
use crate::views::product_grid::ShowProductImage;

const SHOWN_PRODUCTS: i64 = 3;
pub const WIDE_LINK: &str = "flex min-h-13 w-full items-center justify-center rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted sm:w-80";

fn format_product_name(product: &Product) -> String {
    match product.sales_rank {
        Some(place) => format!("{place}. {}", product.title),
        None => product.title.clone(),
    }
}

#[component]
pub fn ShowBestSellers(id: String) -> Element {
    let path = format!("/shops/{id}/products?sort=rank&per_page={SHOWN_PRODUCTS}");
    let page = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Page<Product>>(&path).await }
    });
    let found = page.read().clone();
    match found {
        None => rsx! { ShowLoadingRows {} },
        Some(Err(error)) => rsx! { ShowErrorText { error } },
        Some(Ok(page)) => rsx! { ShowTopProducts { id, page } },
    }
}

#[component]
fn ShowTopProducts(id: String, page: Page<Product>) -> Element {
    let has_places = page
        .data
        .first()
        .is_some_and(|row| row.sales_rank.is_some());
    let (title, detail) = match (page.data.is_empty(), has_places) {
        (true, _) => ("Products", "kilat has no product of this shop yet"),
        (false, true) => ("What sells best here", "The order that the shop shows"),
        (false, false) => (
            "Its newest products",
            "The shop does not show what sells best",
        ),
    };
    let total = page.meta.total_count();
    rsx! {
        section { class: "flex flex-col gap-4",
            div {
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
            }
            for product in page.data {
                ShowTopProduct { key: "{product.id}", product }
            }
            if total > SHOWN_PRODUCTS {
                Link { to: Route::ShopProducts { id }, class: WIDE_LINK, "See all {format_noun_count(total, \"product\")}" }
            }
        }
    }
}

#[component]
fn ShowTopProduct(product: Product) -> Element {
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    rsx! {
        Link { to, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "size-20 shrink-0 overflow-hidden rounded-lg bg-muted", ShowProductImage { product: product.clone() } }
            div { class: "min-w-0",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground group-hover:underline", "{format_product_name(&product)}" }
                if product.price.is_some() {
                    p { class: "text-base leading-6 text-muted-foreground", "{format_price(product.price, &product.currency)}" }
                }
                if let Some(change) = product.place_move {
                    p { class: "text-[0.9375rem] font-semibold leading-6 text-warning", "{format_move(change)}" }
                }
            }
        }
    }
}
