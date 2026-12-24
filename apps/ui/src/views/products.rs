use dioxus::prelude::*;

use crate::views::bookmark_drafts::build_product_bookmark;
use crate::views::save_menu::SaveButton;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::types::Product;
use crate::api::types::ProductSnapshot;
use crate::route::Route;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::pager::Pager;
use crate::ui::segmented::Segmented;
use crate::views::explorer_tabs::ExplorerHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ExportButton;
use crate::views::format::format_price;
use crate::views::format::format_sold_total;
use crate::views::format::format_time;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_query::find_extra_value;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::paged_list::build_options;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::use_viewed_list;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ListToolbar;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::product_grid::ProductGrid;

const PRODUCTS_PATH: &str = "/products";
const DEFAULT_SORT: &str = "sold";
const DEFAULT_LAUNCH: &str = "all";
const DEFAULT_EXTRA: &str = "sort=sold";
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
pub fn Products(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: ALL_SOURCES,
            extra: DEFAULT_EXTRA,
            build_route: |list| Route::Products { list },
        },
    );
    let mut products =
        use_viewed_list::<Product>(PRODUCTS_PATH.to_string(), build_source_view, controls);
    let mut selected = use_signal(|| Option::<Product>::None);
    use_list_scroll(products.read().is_some());
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    rsx! {
        ExplorerHeader {
            ExportButton { path: build_export_path(PRODUCTS_PATH, build_source_view, &controls), name: "products" }
            Button { variant: ButtonVariant::Outline, onclick: move |_| products.restart(),
                Icon { name: IconName::Refresh, class: if is_loading { "animate-spin" } else { "" } }
                "Refresh"
            }
        }
        if let Some(product) = selected() {
            HistoryCard { key: "{product.id}", product, selected }
        }
        Card { class: "overflow-hidden",
            ListToolbar { options: build_options(&SOURCE_FILTERS), controls, placeholder: "Search by title", is_loading }
            ProductFilterBar { controls }
            match &*products.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ErrorText { error: error.clone() } } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    EmptyState { icon: IconName::ShoppingBag, title: "No products", description: "Change the search." }
                },
                Some(Ok(page)) => rsx! {
                    div { class: if is_loading { "opacity-60 transition-opacity" } else { "transition-opacity" },
                        div { class: "p-4",
                            ProductGrid { key: "{page.pagination.page}", products: page.data.clone(), on_select: move |product| selected.set(Some(product)) }
                        }
                    }
                    Pager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
                },
            }
        }
    }
}

#[component]
fn ProductFilterBar(controls: ListControls) -> Element {
    let extra = (controls.extra)();
    let sort = find_extra_value(&extra, "sort").unwrap_or_else(|| DEFAULT_SORT.to_string());
    let launch = find_extra_value(&extra, "launched_within_days")
        .unwrap_or_else(|| DEFAULT_LAUNCH.to_string());
    let kept_sort = sort.clone();
    let kept_launch = launch.clone();
    rsx! {
        div { class: "flex flex-wrap gap-3 border-b border-border px-4 py-3",
            Segmented { options: build_options(&SORT_FILTERS), selected: sort, on_select: move |value: String| controls.set_extra(build_product_extra(&value, &kept_launch)) }
            Segmented { options: build_options(&LAUNCH_FILTERS), selected: launch, on_select: move |value: String| controls.set_extra(build_product_extra(&kept_sort, &value)) }
        }
    }
}

#[component]
fn HistoryCard(product: Product, selected: Signal<Option<Product>>) -> Element {
    let path = format!("/products/{}/history", product.id);
    let history = use_api(move || {
        let path = path.clone();
        async move { fetch_json::<Vec<ProductSnapshot>>(&path).await }
    });
    rsx! {
        Card { class: "animate-in fade-in duration-300",
            CardHeader {
                div { class: "min-w-0",
                    h3 { class: "truncate font-semibold", "{product.title}" }
                    p { class: "text-xs text-muted-foreground", "Each collection saves one snapshot of the price and the sold count." }
                }
                div { class: "flex items-center gap-1.5",
                    SaveButton { draft: build_product_bookmark(&product) }
                    button { class: "grid size-8 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground", onclick: move |_| selected.set(None),
                        Icon { name: IconName::X }
                    }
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
                    span { class: "text-right tabular-nums", "{format_sold_total(snapshot.sold_count)}" }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "products_tests.rs"]
mod tests;
