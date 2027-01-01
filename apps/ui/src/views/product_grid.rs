use dioxus::prelude::*;

use crate::api::media::build_small_source;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::format::format_price;
use crate::views::format::format_source;
use crate::views::place_words::format_move;
use crate::views::place_words::format_place;
use crate::views::product_words::format_row_price;
use crate::views::product_words::format_sold;
use crate::views::product_words::format_versions;
use crate::views::save_menu::ShowSaveButton;

const COVER: &str = "after:absolute after:inset-0 after:rounded-lg outline-none";

#[component]
pub fn ShowProductGrid(products: Vec<Product>, #[props(default)] has_rank: bool) -> Element {
    rsx! {
        div { class: "motion-stagger grid grid-cols-1 gap-x-5 gap-y-6 sm:grid-cols-3 sm:gap-y-9 xl:grid-cols-5",
            for product in products {
                ShowProductTile { key: "{product.id}", rank: product.sales_rank.filter(|_| has_rank), product }
            }
        }
    }
}

#[component]
fn ShowProductTile(product: Product, rank: Option<i32>) -> Element {
    let has_shop_name = rank.is_none();
    let shop_name = product.shop_name.clone().filter(|_| has_shop_name);
    let place = format_place(&product).filter(|_| has_shop_name);
    let fact = product
        .sold_count
        .map(|count| format_sold(Some(count)))
        .or(place);
    let to = Route::ProductPage {
        id: product.id.clone(),
    };
    rsx! {
        div { class: "group relative flex gap-4 rounded-lg focus-within:ring-2 focus-within:ring-ring sm:flex-col sm:gap-3",
            div { class: "relative size-24 shrink-0 overflow-hidden rounded-lg bg-muted sm:aspect-square sm:size-auto",
                ShowProductImage { product: product.clone() }
                if let Some(rank) = rank {
                    span { class: "absolute left-2 top-2 rounded-md bg-background/85 px-2 py-0.5 text-[0.9375rem] font-semibold text-foreground", "#{rank}" }
                }
            }
            div { class: "absolute right-2 top-2 z-10 hidden sm:block", ShowSaveButton { draft: build_product_bookmark(&product) } }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5 self-center sm:self-auto",
                Link { to, class: "line-clamp-2 break-words text-lg font-bold leading-6 text-foreground group-hover:underline sm:text-base {COVER}", "{product.title}" }
                if product.price.is_some() {
                    ShowTilePrice { product: product.clone(), shop_name }
                }
                if let Some(versions) = format_versions(&product) {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground sm:text-sm sm:leading-5", "{versions}" }
                }
                if let Some(change) = product.place_move {
                    p { class: "text-[0.9375rem] font-semibold leading-6 text-warning", "{format_move(change)}" }
                } else if let Some(fact) = fact {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground sm:text-sm sm:leading-5", "{fact}" }
                }
                if product.source != "shopify" {
                    p { class: "text-sm leading-5 text-muted-foreground", "{format_source(&product.source)}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowTilePrice(product: Product, shop_name: Option<String>) -> Element {
    rsx! {
        p { class: "text-base leading-6 text-foreground",
            span { class: "whitespace-nowrap", "{format_row_price(&product)}" }
            if product.was_price.is_some() {
                span { class: "whitespace-nowrap text-muted-foreground", ", was {format_price(product.was_price, &product.currency)}" }
            }
            if let Some(name) = shop_name { " at {name}" }
        }
    }
}

#[component]
pub fn ShowProductImage(product: Product) -> Element {
    let mut is_broken = use_signal(|| false);
    rsx! {
        if let Some(url) = product.image_source().filter(|_| !is_broken()).map(build_small_source) {
            img { class: "size-full object-cover", src: "{url}", alt: "Picture of {product.title}", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
        } else {
            div { class: "grid size-full place-items-center text-muted-foreground", ShowIcon { name: IconName::ShoppingBag, class: "size-8" } }
        }
    }
}
