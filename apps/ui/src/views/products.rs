use dioxus::prelude::*;

use crate::api::early::use_is_loading;
use crate::api::types::Page;
use crate::api::types::Product;
use crate::route::Route;
use crate::ui::page_pile::use_page_pile;
use crate::ui::pager::ShowListTotal;
use crate::ui::pager::ShowPager;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ShowExportButton;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_path_list;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::paged_list::build_controls_path;
use crate::views::paged_list::build_source_view;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;
use crate::views::place_words::find_place_head;
use crate::views::place_words::is_sales_hidden;
use crate::views::place_words::BEST_PLACE;
use crate::views::place_words::CLIMBING;
use crate::views::place_words::SALES_NOTE;
use crate::views::product_choice::ProductChoice;
use crate::views::product_filter::ShowProductFilterSheet;
use crate::views::product_grid::ShowProductGrid;
use crate::views::product_presets::ShowProductPresets;
use crate::views::product_start::add_brand_view;
use crate::views::product_start::ShowNoProducts;
use crate::views::product_table::ShowProductTable;
use crate::views::product_words::format_list_origin;
use crate::views::setup::ShowSetupStart;

pub const PRODUCTS_PATH: &str = "/products";
const DEFAULT_EXTRA: &str = "";
pub const START: ListStart = ListStart {
    view: ALL_SOURCES,
    extra: DEFAULT_EXTRA,
    build_route: |list| Route::Products { list },
};

#[component]
pub fn ShowProducts(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, START);
    let shown = use_market();
    let products = use_path_list::<Product>(controls, move || {
        let path = build_controls_path(PRODUCTS_PATH, build_source_view, &controls);
        let path = add_brand_view(&path, &(controls.search)());
        shown.find_view().map(|view| add_view(&path, &view))
    });
    let is_loading = use_is_loading(products);
    let pile = use_page_pile(products, Some(controls.key));
    let market = shown.find_view().unwrap_or_default();
    let export_path = build_export_path(PRODUCTS_PATH, build_source_view, &controls);
    let export_path = add_brand_view(&export_path, &(controls.search)());
    let export_path = add_view(&export_path, &market);
    let mut is_filter_open = use_signal(|| false);
    let has_market_sales = shown.has_source("tokopedia");
    let choice = ProductChoice::read(&(controls.source)(), &(controls.extra)(), has_market_sales);
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search by product or shop", is_loading,
            ShowFilterButton { onclick: move |()| is_filter_open.set(true) }
        }
        ShowSetupStart {}
        ShowProductPresets { controls, choice: choice.clone() }
        if is_filter_open() {
            ShowProductFilterSheet { controls, on_close: move |()| is_filter_open.set(false) }
        }
        match &*products.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(page)) if page.data.is_empty() => rsx! {
                ShowNoProducts { controls }
            },
            Some(Ok(page)) => rsx! { ShowProductList { controls, choice, rows: pile.build_rows(page), page: page.clone(), is_loading, export_path } },
        }
    }
}

#[component]
fn ShowProductHead(choice: ProductChoice, products: Vec<Product>) -> Element {
    let head = products
        .first()
        .and_then(|first| find_place_head(&choice.sort, first));
    let title = head.map_or_else(|| choice.find_title(), |head| head.title.to_string());
    let detail = head.map(|head| head.detail.to_string());
    let detail = detail.or_else(|| format_list_origin(&products));
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold text-foreground", "{title}" }
            if let Some(detail) = detail {
                p { class: "text-[0.9375rem] text-muted-foreground", "{detail}" }
            }
        }
    }
}

#[component]
fn ShowOtherSort(controls: ListControls, choice: ProductChoice) -> Element {
    let has_search = !(controls.search)().trim().is_empty();
    let (sort, label) = if has_search {
        ("newest", "See all products that fit")
    } else {
        (BEST_PLACE, "See the best sellers of these shops")
    };
    rsx! {
        button { r#type: "button", class: "inline-flex h-11 w-fit cursor-pointer items-center rounded-md border border-border px-4 text-[0.9375rem] font-semibold text-foreground hover:bg-muted",
            onclick: move |_| {
                let next = ProductChoice { sort: sort.to_string(), ..choice.clone() };
                controls.set_extra(next.build_extra());
            },
            "{label}"
        }
    }
}

#[component]
fn ShowProductList(
    controls: ListControls,
    choice: ProductChoice,
    rows: Vec<Product>,
    page: Page<Product>,
    is_loading: bool,
    export_path: String,
) -> Element {
    let is_dim = is_loading && (controls.page)() == 1;
    let has_moves = rows.first().is_some_and(|first| first.place_move.is_some());
    rsx! {
        div { class: "flex items-end justify-between gap-4",
            ShowProductHead { choice: choice.clone(), products: rows.clone() }
            div { class: "hidden lg:block", ShowExportButton { path: export_path, name: "products" } }
        }
        ShowListTotal { pagination: page.meta.clone(), noun: "products" }
        div { class: if is_dim { "opacity-60 transition-opacity" } else { "transition-opacity" },
            ShowProductTable { products: rows.clone() }
            div { class: "xl:hidden", ShowProductGrid { products: rows.clone() } }
        }
        if is_sales_hidden(&rows) {
            p { class: "text-[0.9375rem] text-muted-foreground", "{SALES_NOTE}" }
        }
        if choice.sort == CLIMBING && has_moves {
            ShowOtherSort { controls, choice: choice.clone() }
        }
        ShowPager { pagination: page.meta.clone(), noun: "products", is_loading, on_change: move |target| controls.set_page(target) }
    }
}
