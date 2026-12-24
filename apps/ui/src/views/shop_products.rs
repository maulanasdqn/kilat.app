use dioxus::prelude::*;

use crate::api::types::Product;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::pager::ShowPager;
use crate::views::format::format_price;
use crate::views::format::format_time;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_filter_controls;
use crate::views::paged_list::use_keyed_list;
use crate::views::paged_list::ShowListToolbar;

const SORT_KEY: &str = "sort";
const DEFAULT_SORT: &str = "rank";
const SORT_FILTERS: [(&str, &str); 4] = [
    ("rank", "Best sellers"),
    ("newest", "Newest"),
    ("price_high", "Price high"),
    ("price_low", "Price low"),
];

#[component]
pub fn ShowShopProducts(id: String) -> Element {
    let controls = use_filter_controls(DEFAULT_SORT);
    let products = use_keyed_list::<Product>(format!("/shops/{id}/products"), SORT_KEY, controls);
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    rsx! {
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&SORT_FILTERS), controls, placeholder: "Search by title", is_loading }
            match &*products.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Change the search, or collect this shop again." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: "motion-stagger grid grid-cols-2 gap-4 p-4 sm:grid-cols-3 lg:grid-cols-5",
                        for product in page.data.clone() {
                            ShowProductTile { key: "{product.id}", product }
                        }
                    }
                    ShowPager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowProductTile(product: Product) -> Element {
    let launched = product
        .launched_at
        .as_deref()
        .map(format_time)
        .unwrap_or_default();
    rsx! {
        a { class: "motion-lift group flex cursor-pointer flex-col gap-2", href: "{product.source_url}", target: "_blank", rel: "noopener noreferrer",
            div { class: "relative aspect-square overflow-hidden rounded-md border border-border bg-muted",
                if let Some(url) = product.image_source() {
                    img { class: "size-full object-cover transition-transform duration-300 group-hover:scale-105", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                }
                if let Some(rank) = product.sales_rank {
                    span { class: "absolute left-1.5 top-1.5 rounded bg-background/85 px-1.5 text-xs font-semibold text-primary", "#{rank}" }
                }
            }
            p { class: "line-clamp-2 text-sm font-medium text-foreground group-hover:text-primary", "{product.title}" }
            div { class: "flex items-center justify-between text-xs text-muted-foreground",
                span { class: "tabular-nums text-foreground", "{format_price(product.price, &product.currency)}" }
                span { "{launched}" }
            }
        }
    }
}
