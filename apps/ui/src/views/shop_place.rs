use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_count;
use crate::views::format::format_price;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::place_words::format_move;
use crate::views::product_grid::ShowProductImage;

const SHOWN_PRODUCTS: i64 = 8;
const MEDAL_PLACES: i32 = 3;
pub const PANEL: &str = "flex min-w-0 flex-col gap-4 rounded-2xl border border-border bg-card p-5";
const ALL_LINK: &str = "inline-flex min-h-8 shrink-0 items-center rounded-full bg-primary px-3.5 text-sm font-semibold text-primary-foreground hover:bg-primary/85";

fn format_product_name(product: &Product) -> String {
    match product.sales_rank {
        Some(place) => format!("{place}. {}", product.title),
        None => product.title.clone(),
    }
}

#[component]
pub fn ShowPanelHead(
    icon: IconName,
    title: &'static str,
    count: String,
    all: Option<Route>,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-3",
            ShowIcon { name: icon, class: "size-4 text-muted-foreground" }
            h2 { class: "text-base font-semibold text-foreground", "{title}" }
            span { class: "text-base font-semibold tabular-nums text-muted-foreground", "{count}" }
            if let Some(to) = all {
                Link { to, class: ALL_LINK, "View all" }
            }
        }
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
    let all = (total > SHOWN_PRODUCTS).then_some(Route::ShopProducts { id });
    rsx! {
        section { class: PANEL,
            ShowPanelHead { icon: IconName::ShoppingBag, title, count: format_count(total), all }
            p { class: "-mt-2 text-sm leading-5 text-muted-foreground", "{detail}" }
            div { class: "motion-stagger grid grid-cols-2 gap-3 sm:grid-cols-4",
                for product in page.data {
                    ShowTopProduct { key: "{product.id}", product }
                }
            }
        }
    }
}

fn find_medal_look(place: i32) -> &'static str {
    match place {
        1 => "bg-primary text-primary-foreground",
        2 => "bg-foreground/80 text-background",
        _ => "bg-warning/80 text-background",
    }
}

#[component]
fn ShowTopProduct(product: Product) -> Element {
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    rsx! {
        Link { to, class: "motion-lift group flex flex-col overflow-hidden rounded-xl border border-border bg-card outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "relative aspect-square w-full overflow-hidden bg-muted",
                ShowProductImage { product: product.clone() }
                if let Some(place) = product.sales_rank.filter(|place| *place <= MEDAL_PLACES) {
                    span { class: "absolute left-2 top-2 grid size-7 place-items-center rounded-full text-xs font-bold {find_medal_look(place)}", "{place}" }
                }
            }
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
