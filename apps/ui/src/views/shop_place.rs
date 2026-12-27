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

const SHOWN_PRODUCTS: i64 = 8;
const ALL_LINK: &str = "inline-flex min-h-10 shrink-0 items-center rounded-full border border-border px-4 text-sm font-semibold text-foreground hover:bg-muted";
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
            div { class: "flex flex-wrap items-end justify-between gap-3",
                div {
                    h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
                }
                if total > SHOWN_PRODUCTS {
                    Link { to: Route::ShopProducts { id }, class: ALL_LINK, "See all {format_noun_count(total, \"product\")}" }
                }
            }
            div { class: "motion-stagger grid grid-cols-2 gap-3 sm:grid-cols-4",
                for product in page.data {
                    ShowTopProduct { key: "{product.id}", product }
                }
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
        Link { to, class: "motion-lift group flex flex-col overflow-hidden rounded-xl border border-border bg-card outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "aspect-square w-full overflow-hidden bg-muted", ShowProductImage { product: product.clone() } }
            div { class: "flex min-w-0 flex-col gap-0.5 p-3",
                p { class: "line-clamp-2 break-words text-[0.9375rem] font-semibold leading-5 text-foreground group-hover:underline", "{format_product_name(&product)}" }
                if product.price.is_some() {
                    p { class: "text-sm leading-5 text-muted-foreground", "{format_price(product.price, &product.currency)}" }
                }
                if let Some(change) = product.place_move {
                    p { class: "text-sm font-semibold leading-5 text-warning", "{format_move(change)}" }
                }
            }
        }
    }
}
