use dioxus::prelude::*;

use crate::api::shop_types::ShopSummary;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::page_pile::use_page_pile;
use crate::ui::pager::ShowListTotal;
use crate::ui::pager::ShowPager;
use crate::views::brand_words::find_shop_address;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::export_button::ShowExportButton;
use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::filter_sheet::ShowFilterSheet;
use crate::views::filter_sheet::ShowSortList;
use crate::views::follow_address::ShowFollowAddress;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_path_list;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::paged_list::build_list_path;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ListRequest;
use crate::views::shop_card::ShowShopList;
use crate::views::shop_presets::ShowShopPresets;
use crate::views::shop_table::ShowShopTable;
use crate::views::shop_type::ShopType;
use crate::views::shop_type::ShowTypeSheet;

const SHOPS_PATH: &str = "/shops";
const EXPORT_PATH: &str = "/shops/export";
const NEW_SHOPS: &str = "new";
const DEFAULT_PRESET: &str = "launches";
const PRESETS: [(&str, &str); 6] = [
    (DEFAULT_PRESET, "The most new products first"),
    ("growth", "The fastest growth first"),
    (NEW_SHOPS, "New shops first"),
    ("ads", "The most ads first"),
    ("products", "The most products first"),
    ("recent", "Last read first"),
];

fn find_preset_title(view: &str) -> &'static str {
    let found = PRESETS.iter().find(|(value, _)| *value == view);
    found.map_or(PRESETS[0].1, |(_, label)| label)
}

pub fn build_shop_view(view: &str) -> String {
    match view {
        NEW_SHOPS => "sort=launches&opened_within_days=365".to_string(),
        sort => build_sort_view(sort),
    }
}

fn build_shops_path(base: &str, controls: &ListControls) -> String {
    let search = (controls.search)();
    let search = find_shop_address(&search).unwrap_or(search);
    build_list_path(&ListRequest {
        base,
        view: &build_shop_view(&(controls.source)()),
        search: &search,
        page: (controls.page)(),
        extra: &ShopType::read(&(controls.extra)()).build_view(&search),
    })
}

#[component]
pub fn ShowShops(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_PRESET,
            extra: "",
            build_route: |list| Route::Shops { list },
        },
    );
    let mut version = use_signal(|| 0);
    let shops = use_path_list::<ShopSummary>(controls, move || {
        version();
        Some(build_shops_path(SHOPS_PATH, &controls))
    });
    let mut is_sort_open = use_signal(|| false);
    let is_loading = matches!(shops.state()(), UseResourceState::Pending);
    let pile = use_page_pile(shops, Some(controls.key));
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Name or shop address", is_loading,
            ShowFilterButton { onclick: move |()| is_sort_open.set(true) }
        }
        if is_sort_open() {
            ShowShopSortSheet { controls, on_close: move |()| is_sort_open.set(false) }
        }
        ShowShopPresets { controls }
        ShowShopsHead { controls }
        match &*shops.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(page)) if page.data.is_empty() => rsx! {
                ShowNoShops { controls, on_change: move |()| version += 1 }
            },
            Some(Ok(page)) => rsx! { ShowShopPage { controls, rows: pile.build_rows(page), page: page.clone(), is_loading } },
        }
    }
}

#[component]
fn ShowShopsHead(controls: ListControls) -> Element {
    let mut is_type_open = use_signal(|| false);
    let choice = ShopType::read(&(controls.extra)());
    let search = (controls.search)();
    let title = match find_shop_address(&search) {
        Some(_) => "Shops with this address".to_string(),
        None => choice.format_title(&search, &(use_market().types)()),
    };
    rsx! {
        if is_type_open() {
            ShowTypeSheet { controls, on_close: move |()| is_type_open.set(false) }
        }
        div { class: "flex items-start justify-between gap-4",
            div { class: "min-w-0",
                h2 { class: "break-words text-xl font-bold leading-7 text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{find_preset_title(&(controls.source)())}" }
            }
            button { r#type: "button", class: "-my-2 h-11 shrink-0 cursor-pointer text-base font-semibold text-foreground hover:underline", aria_label: "Change what the shop sells", onclick: move |_| is_type_open.set(true), "Change" }
        }
    }
}

#[component]
fn ShowShopPage(
    controls: ListControls,
    rows: Vec<ShopSummary>,
    page: Page<ShopSummary>,
    is_loading: bool,
) -> Element {
    let is_dim = is_loading && (controls.page)() == 1;
    let look = if is_dim { "opacity-60" } else { "" };
    rsx! {
        ShowListTotal { pagination: page.meta.clone(), noun: "shops" }
        div { class: "transition-opacity {look}",
            ShowShopTable { shops: rows.clone() }
            div { class: "xl:hidden", ShowShopList { shops: rows } }
        }
        ShowPager { pagination: page.meta, noun: "shops", is_loading, on_change: move |target| controls.set_page(target) }
        div {
            p { class: "text-lg font-bold text-foreground", "Is a shop missing?" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "Write its address in the search, and follow it" }
        }
        div { class: "hidden lg:block", ShowExportButton { path: build_shops_path(EXPORT_PATH, &controls), name: "shops" } }
    }
}

#[component]
fn ShowNoShops(controls: ListControls, on_change: EventHandler<()>) -> Element {
    if let Some(domain) = find_shop_address(&(controls.search)()) {
        return rsx! {
            div { key: "{domain}", class: "flex flex-col gap-3",
                p { class: "text-base text-muted-foreground", "kilat does not know this shop yet" }
                ShowFollowAddress { domain, on_change }
            }
        };
    }
    rsx! {
        div { class: "flex flex-col items-start gap-4 py-6",
            div {
                p { class: "text-lg font-bold text-foreground", "No shop fits yet" }
                p { class: "text-base text-muted-foreground", "Write the address of a shop in the search, and follow it" }
            }
            button { r#type: "button", class: "h-12 cursor-pointer rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted", onclick: move |_| { let mut search = controls.search; search.set(String::new()); controls.set_extra(ShopType::All.build_extra()); }, "Show all shops" }
        }
    }
}

#[component]
fn ShowShopSortSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let mut view = use_signal(|| (controls.source)());
    let save = move |()| {
        controls.set_view(view());
        on_close.call(());
    };
    rsx! {
        ShowFilterSheet { title: "Sort the shops", label: "Show the shops", on_save: save, on_clear: move |()| view.set(DEFAULT_PRESET.to_string()), on_close,
            ShowSortList { options: build_choices(&PRESETS), selected: view(), on_pick: move |sort| view.set(sort) }
        }
    }
}

#[cfg(test)]
#[path = "shops_tests.rs"]
mod tests;
