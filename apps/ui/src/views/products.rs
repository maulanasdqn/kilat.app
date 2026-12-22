use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::Product;
use crate::api::types::ProductSnapshot;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::views::format::format_optional_count;
use crate::views::format::format_price;
use crate::views::format::format_time;
use crate::views::load_state::ErrorCard;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingCard;
use crate::views::product_table::ProductTable;

const PRODUCT_LIMIT_PATH: &str = "/products?limit=200";
const ALL_SOURCES: &str = "all";
const SOURCE_FILTERS: [(&str, &str); 3] = [
    (ALL_SOURCES, "All"),
    ("tokopedia", "Tokopedia"),
    ("lazada", "Lazada"),
];

fn filter_products(products: &[Product], source: &str, query: &str) -> Vec<Product> {
    let query = query.to_lowercase();
    let mut shown: Vec<Product> = products
        .iter()
        .filter(|product| source == ALL_SOURCES || product.source == source)
        .filter(|product| query.is_empty() || product.title.to_lowercase().contains(&query))
        .cloned()
        .collect();
    shown.sort_by_key(|product| std::cmp::Reverse(product.sold_count.unwrap_or(0)));
    shown
}

fn build_source_options() -> Vec<SegmentOption> {
    SOURCE_FILTERS
        .iter()
        .map(|(value, label)| SegmentOption {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

#[component]
pub fn Products() -> Element {
    let mut products = use_api(|connection| {
        fetch_json::<Vec<Product>>(ApiTarget::build_tenant_target(
            connection,
            PRODUCT_LIMIT_PATH,
        ))
    });
    let selected = use_signal(|| Option::<Product>::None);
    rsx! {
        PageHeader { title: "Products", description: "Marketplace products that kilat collected, with the most sold first.",
            Button { variant: ButtonVariant::Outline, onclick: move |_| products.restart(),
                Icon { name: IconName::Refresh }
                "Refresh"
            }
        }
        match &*products.read() {
            None => rsx! { LoadingCard {} },
            Some(Err(error)) => rsx! { ErrorCard { error: error.clone() } },
            Some(Ok(list)) => rsx! { ProductBrowser { products: list.clone(), selected } },
        }
    }
}

#[component]
fn ProductBrowser(products: Vec<Product>, selected: Signal<Option<Product>>) -> Element {
    let mut source = use_signal(|| ALL_SOURCES.to_string());
    let mut query = use_signal(String::new);
    let shown = filter_products(&products, &source(), &query());
    let count = shown.len();
    rsx! {
        if let Some(product) = selected() {
            HistoryCard { key: "{product.id}", product, selected }
        }
        Card { class: "overflow-hidden",
            div { class: "flex flex-col gap-3 border-b border-border p-4 lg:flex-row lg:items-center lg:justify-between",
                Segmented { options: build_source_options(), selected: source(), on_select: move |value| source.set(value) }
                div { class: "flex items-center gap-3",
                    span { class: "text-xs text-muted-foreground", "{count} products" }
                    label { class: "flex h-9 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm focus-within:border-primary/50 lg:w-72",
                        Icon { name: IconName::Search, class: "text-muted-foreground" }
                        input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "Search by title", value: "{query}", oninput: move |event| query.set(event.value()) }
                    }
                }
            }
            if shown.is_empty() {
                EmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Collect products on the Collect page." }
            } else {
                ProductTable { products: shown, on_select: move |product| selected.set(Some(product)) }
            }
        }
    }
}

#[component]
fn HistoryCard(product: Product, selected: Signal<Option<Product>>) -> Element {
    let path = format!("/products/{}/history", product.id);
    let history = use_api(move |connection| {
        let path = path.clone();
        async move {
            fetch_json::<Vec<ProductSnapshot>>(ApiTarget::build_tenant_target(connection, &path))
                .await
        }
    });
    rsx! {
        Card { class: "animate-in fade-in duration-300",
            CardHeader {
                div { class: "min-w-0",
                    h3 { class: "truncate font-semibold", "{product.title}" }
                    p { class: "text-xs text-muted-foreground", "Each collection saves one snapshot of the price and the sold count." }
                }
                button { class: "grid size-8 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground", onclick: move |_| selected.set(None),
                    Icon { name: IconName::X }
                }
            }
            CardContent {
                match &*history.read() {
                    None => rsx! { p { class: "text-sm text-muted-foreground", "Loading the history" } },
                    Some(Err(error)) => rsx! { ErrorText { error: error.clone() } },
                    Some(Ok(snapshots)) => rsx! { SnapshotList { snapshots: snapshots.clone(), currency: product.currency.clone() } },
                }
            }
        }
    }
}

#[component]
fn SnapshotList(snapshots: Vec<ProductSnapshot>, currency: String) -> Element {
    rsx! {
        div { class: "divide-y divide-border text-sm",
            for snapshot in snapshots {
                div { class: "grid grid-cols-3 gap-3 py-2",
                    span { class: "text-muted-foreground", "{format_time(&snapshot.captured_at)}" }
                    span { class: "text-right tabular-nums", "{format_price(snapshot.price, &currency)}" }
                    span { class: "text-right tabular-nums", "{format_optional_count(snapshot.sold_count)} sold" }
                }
            }
        }
    }
}
