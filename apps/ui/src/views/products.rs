use dioxus::prelude::*;

use crate::api::types::Product;
use crate::route::Route;
use crate::ui::pager::ShowPager;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ShowExportButton;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::market_list::use_market_list;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::product_filter::ProductChoice;
use crate::views::product_filter::ShowProductFilterSheet;
use crate::views::product_grid::ShowProductGrid;
use crate::views::product_words::format_list_origin;

const PRODUCTS_PATH: &str = "/products";
const DEFAULT_EXTRA: &str = "sort=sold";

#[component]
pub fn ShowProducts(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: ALL_SOURCES,
            extra: DEFAULT_EXTRA,
            build_route: |list| Route::Products { list },
        },
    );
    let products = use_market_list::<Product>(PRODUCTS_PATH, controls, |_| true);
    use_list_scroll(products.read().is_some());
    let is_loading = matches!(products.state()(), UseResourceState::Pending);
    let market = use_market().find_view().unwrap_or_default();
    let export_path = add_view(
        &build_export_path(PRODUCTS_PATH, build_source_view, &controls),
        &market,
    );
    let mut is_filter_open = use_signal(|| false);
    let title = ProductChoice::read(&(controls.source)(), &(controls.extra)()).find_title();
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search by product or shop", is_loading,
            ShowFilterButton { onclick: move |()| is_filter_open.set(true) }
        }
        if is_filter_open() {
            ShowProductFilterSheet { controls, on_close: move |()| is_filter_open.set(false) }
        }
        match &*products.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(page)) if page.data.is_empty() => rsx! {
                div { class: "py-10",
                    p { class: "text-lg font-bold text-foreground", "No product fits" }
                    p { class: "text-muted-foreground", "Try fewer words, or change the filter." }
                }
            },
            Some(Ok(page)) => rsx! {
                div { class: "flex items-end justify-between gap-4",
                    div { class: "flex flex-col gap-1",
                        h2 { class: "text-xl font-bold text-foreground", "{title}" }
                        if let Some(origin) = format_list_origin(&page.data) {
                            p { class: "text-[15px] text-muted-foreground", "{origin}" }
                        }
                    }
                    div { class: "hidden lg:block", ShowExportButton { path: export_path.clone(), name: "products" } }
                }
                div { class: if is_loading { "opacity-60 transition-opacity" } else { "transition-opacity" },
                    ShowProductGrid { key: "{page.pagination.page}", products: page.data.clone() }
                }
                ShowPager { pagination: page.pagination.clone(), noun: "products", on_change: move |target| controls.set_page(target) }
            },
        }
    }
}
