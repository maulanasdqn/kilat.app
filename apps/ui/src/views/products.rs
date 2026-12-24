use dioxus::prelude::*;

use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::save_menu::ShowSaveButton;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::session::use_api;
use crate::api::types::Product;
use crate::api::types::ProductSnapshot;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::ui::segmented::ShowSegmented;
use crate::views::explorer_tabs::ShowExplorerHeader;
use crate::views::export_button::ShowExportButton;
use crate::views::format::format_optional_count;
use crate::views::format::format_price;
use crate::views::format::format_time;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::use_extra_controls;
use crate::views::paged_list::use_paged_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ShowListToolbar;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::paged_list::SOURCE_KEY;
use crate::views::product_grid::ShowProductGrid;

const PRODUCTS_PATH: &str = "/products";
const DEFAULT_SORT: &str = "sold";
const DEFAULT_LAUNCH: &str = "all";
const SORT_FILTERS: [(&str, &str); 4] = [
    ("sold", "Most sold"),
    ("newest", "Newest launch"),
    ("price_high", "Price high"),
    ("price_low", "Price low"),
];
const LAUNCH_FILTERS: [(&str, &str); 4] = [
    ("all", "Any launch"),
    ("7", "Last 7 days"),
    ("30", "Last 30 days"),
    ("90", "Last 90 days"),
];

pub fn build_product_extra(sort: &str, launch: &str) -> String {
    match launch.parse::<i64>() {
        Ok(days) => format!("sort={sort}&launched_within_days={days}"),
        Err(_) => format!("sort={sort}"),
    }
}
const SOURCE_FILTERS: [(&str, &str); 4] = [
    (ALL_SOURCES, "All"),
    ("tokopedia", "Tokopedia"),
    ("lazada", "Lazada"),
    ("shopify", "Shopify"),
];

#[component]
pub fn ShowProducts() -> Element {
    let controls = use_extra_controls(
        ALL_SOURCES,
        build_product_extra(DEFAULT_SORT, DEFAULT_LAUNCH),
    );
    let mut products = use_paged_list::<Product>(PRODUCTS_PATH, controls);
    let mut selected = use_signal(|| Option::<Product>::None);
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    rsx! {
        ShowExplorerHeader {
            ShowExportButton { base: PRODUCTS_PATH, filter_key: SOURCE_KEY, controls, name: "products" }
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| products.restart(),
                ShowIcon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        if let Some(product) = selected() {
            ShowHistoryCard { key: "{product.id}", product, selected }
        }
        ShowCard { class: "overflow-hidden",
            ShowListToolbar { options: build_options(&SOURCE_FILTERS), controls, placeholder: "Search by title", is_loading }
            ShowProductFilters { controls }
            match &*products.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Change the search, or collect products on the Collect page." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "opacity-60 transition-opacity" } else { "transition-opacity" },
                        div { class: "p-4",
                            ShowProductGrid { key: "{page.pagination.page}", products: page.data.clone(), on_select: move |product| selected.set(Some(product)) }
                        }
                    }
                    ShowPager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ShowProductFilters(controls: ListControls) -> Element {
    let mut sort = use_signal(|| DEFAULT_SORT.to_string());
    let mut launch = use_signal(|| DEFAULT_LAUNCH.to_string());
    rsx! {
        div { class: "flex flex-wrap gap-3 border-b border-border px-4 py-3",
            ShowSegmented { options: build_options(&SORT_FILTERS), selected: sort(), on_select: move |value: String| {
                controls.set_extra(build_product_extra(&value, &launch()));
                sort.set(value);
            } }
            ShowSegmented { options: build_options(&LAUNCH_FILTERS), selected: launch(), on_select: move |value: String| {
                controls.set_extra(build_product_extra(&sort(), &value));
                launch.set(value);
            } }
        }
    }
}

#[component]
fn ShowHistoryCard(product: Product, selected: Signal<Option<Product>>) -> Element {
    let path = format!("/products/{}/history", product.id);
    let history = use_api(move |connection| {
        let path = path.clone();
        async move {
            fetch_json::<Vec<ProductSnapshot>>(ApiTarget::build_tenant_target(connection, &path))
                .await
        }
    });
    rsx! {
        ShowCard { class: "animate-in fade-in duration-300",
            ShowCardHeader {
                div { class: "min-w-0",
                    h3 { class: "truncate font-semibold", "{product.title}" }
                    p { class: "text-xs text-muted-foreground", "Each collection saves one snapshot of the price and the sold count." }
                }
                div { class: "flex items-center gap-1.5",
                    ShowSaveButton { draft: build_product_bookmark(&product) }
                    button { class: "grid size-8 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground", onclick: move |_| selected.set(None),
                        ShowIcon { name: IconName::X }
                    }
                }
            }
            ShowCardContent {
                match &*history.read() {
                    None => rsx! { p { class: "text-sm text-muted-foreground", "Loading the history" } },
                    Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                    Some(Ok(snapshots)) => rsx! { ShowSnapshotList { snapshots: snapshots.clone(), currency: product.currency.clone() } },
                }
            }
        }
    }
}

#[component]
fn ShowSnapshotList(snapshots: Vec<ProductSnapshot>, currency: String) -> Element {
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

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
