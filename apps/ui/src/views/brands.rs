use dioxus::prelude::*;

use crate::api::ad_types::Advertiser;
use crate::api::brand_types::FollowedBrand;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shop_types::WaitingShop;
use crate::route::Route;
use crate::ui::page_pile::use_page_pile;
use crate::ui::pager::ShowListTotal;
use crate::ui::pager::ShowPager;
use crate::views::brand_rows::FollowState;
use crate::views::brand_rows::ShowBrandRows;
use crate::views::brand_sort::ShowBrandSortSheet;
use crate::views::brand_sort::DEFAULT_SORT;
use crate::views::brand_words::find_shop_address;
use crate::views::brand_words::has_brand_words;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ShowExportButton;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::follow_address::ShowFollowAddress;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_path_list;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::market_line::ShowCountryButton;
use crate::views::market_line::ShowMarketLine;
use crate::views::paged_list::build_controls_path;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::ListControls;
use crate::views::waiting_shops::use_waiting_shops;
use crate::views::waiting_shops::ShowWaitingShops;

const BRANDS_PATH: &str = "/advertisers";
const OTHERS_VIEW: &str = "followed=false";
const BRANDS_START: ListStart = ListStart {
    view: DEFAULT_SORT,
    extra: "",
    build_route: |list| Route::Brands { list },
};

#[component]
pub fn ShowBrands(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, BRANDS_START);
    let mut version = use_signal(|| 0);
    let followed = use_api(move || {
        version();
        async { fetch_json::<Vec<FollowedBrand>>("/brands/followed").await }
    });
    let mut is_sort_open = use_signal(|| false);
    let search = (controls.search)();
    let on_change = move |()| version += 1;
    let rows = match &*followed.read() {
        Some(Ok(rows)) => rows.clone(),
        _ => Vec::new(),
    };
    let waiting = use_waiting_shops(version, EventHandler::new(on_change));
    let has_followed = !rows.is_empty();
    let shown: Vec<FollowedBrand> = rows
        .into_iter()
        .filter(|row| has_brand_words(row, &search))
        .collect();
    let address = find_new_address(&search, &shown, &waiting.read());
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search a brand or shop address", is_loading: false,
            ShowFilterButton { onclick: move |()| is_sort_open.set(true) }
        }
        if is_sort_open() {
            ShowBrandSortSheet { controls, on_close: move |()| is_sort_open.set(false) }
        }
        if let Some(domain) = address {
            ShowFollowAddress { key: "{domain}", domain, on_change }
        }
        if let Some(Err(error)) = &*followed.read() {
            ShowErrorText { error: error.clone() }
        }
        ShowFollowedBrands { rows: shown, waiting, on_change }
        ShowOtherBrands { controls, version, has_followed, on_change }
    }
}

fn find_new_address(
    search: &str,
    shown: &[FollowedBrand],
    waiting: &[WaitingShop],
) -> Option<String> {
    let is_waiting = |domain: &str| waiting.iter().any(|row| row.domain == domain);
    let address = find_shop_address(search).filter(|_| shown.is_empty());
    address.filter(|domain| !is_waiting(domain))
}

#[component]
fn ShowFollowedBrands(
    rows: Vec<FollowedBrand>,
    waiting: Signal<Vec<WaitingShop>>,
    on_change: EventHandler<()>,
) -> Element {
    if rows.is_empty() && waiting.read().is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-1",
            h2 { class: "text-lg font-bold text-foreground", "Competitors you follow" }
            ShowWaitingShops { rows: waiting(), on_change }
            ShowBrandRows { rows, state: FollowState::Following, on_change }
        }
    }
}

#[component]
fn ShowOtherBrands(
    controls: ListControls,
    version: ReadSignal<i32>,
    has_followed: bool,
    on_change: EventHandler<()>,
) -> Element {
    let market = use_market();
    let brands = use_path_list::<Advertiser>(controls, move || {
        version();
        let path = build_controls_path(BRANDS_PATH, build_sort_view, &controls);
        let view = market.find_view()?;
        Some(add_view(&add_view(&path, OTHERS_VIEW), &view))
    });
    let is_loading = matches!(brands.state()(), UseResourceState::Pending);
    let pile = use_page_pile(brands, Some(controls.key));
    let is_country_open = use_signal(|| false);
    let export_path = build_export_path(BRANDS_PATH, build_sort_view, &controls);
    let export_path = add_view(&export_path, &market.find_view().unwrap_or_default());
    let lead = if has_followed {
        "More brands with ads in"
    } else {
        "Brands with ads in"
    };
    rsx! {
        section { class: "flex flex-col gap-1",
            ShowMarketLine { controls, is_open: is_country_open, lead, is_title: true }
            match &*brands.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(page)) if page.data.is_empty() => rsx! { ShowNoBrands { controls, is_country_open } },
                Some(Ok(page)) => rsx! {
                    ShowListTotal { pagination: page.meta.clone(), noun: "brands" }
                    ShowBrandRows { rows: pile.build_rows(page).into_iter().map(FollowedBrand::from).collect::<Vec<_>>(), state: FollowState::Open, on_change }
                    ShowPager { pagination: page.meta.clone(), noun: "brands", is_loading, on_change: move |target| controls.set_page(target) }
                    div { class: "hidden lg:block", ShowExportButton { path: export_path.clone(), name: "brands" } }
                },
            }
        }
    }
}

#[component]
fn ShowNoBrands(controls: ListControls, is_country_open: Signal<bool>) -> Element {
    let hint = match find_shop_address(&(controls.search)()) {
        Some(_) => "No other brand fits",
        None => "No other brand fits. Write the address of a shop to follow it",
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4 py-6",
            p { class: "text-base text-muted-foreground", "{hint}" }
            ShowCountryButton { is_open: is_country_open }
        }
    }
}
