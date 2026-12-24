use dioxus::prelude::*;

use crate::api::ad_types::Advertiser;
use crate::api::brand_types::FollowedBrand;
use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::pager::Pager;
use crate::views::brand_rows::BrandRows;
use crate::views::brand_rows::FollowAddress;
use crate::views::brand_rows::FollowState;
use crate::views::brand_sort::BrandSortSheet;
use crate::views::brand_sort::DEFAULT_SORT;
use crate::views::brand_words::find_shop_address;
use crate::views::brand_words::has_brand_words;
use crate::views::discover::DiscoverHeader;
use crate::views::export_button::build_export_path;
use crate::views::export_button::ExportButton;
use crate::views::filter_sheet::FilterButton;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_loader::use_path_list;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::market_line::CountryButton;
use crate::views::market_line::MarketLine;
use crate::views::paged_list::build_controls_path;
use crate::views::paged_list::build_sort_view;
use crate::views::paged_list::ListControls;

const BRANDS_PATH: &str = "/advertisers";
const OTHERS_VIEW: &str = "followed=false";

#[component]
pub fn Brands(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: DEFAULT_SORT,
            extra: "",
            build_route: |list| Route::Brands { list },
        },
    );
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
    let has_followed = !rows.is_empty();
    let shown: Vec<FollowedBrand> = rows
        .into_iter()
        .filter(|row| has_brand_words(row, &search))
        .collect();
    let address = find_shop_address(&search).filter(|_| shown.is_empty());
    rsx! {
        DiscoverHeader { controls, placeholder: "Search a brand or shop address", is_loading: false,
            FilterButton { onclick: move |()| is_sort_open.set(true) }
        }
        if is_sort_open() {
            BrandSortSheet { controls, on_close: move |()| is_sort_open.set(false) }
        }
        if let Some(domain) = address {
            FollowAddress { key: "{domain}", domain, on_change }
        }
        if let Some(Err(error)) = &*followed.read() {
            ErrorText { error: error.clone() }
        }
        if !shown.is_empty() {
            section { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-bold text-foreground", "Competitors you follow" }
                BrandRows { rows: shown, state: FollowState::Following, on_change }
            }
        }
        OtherBrands { controls, version, has_followed, on_change }
    }
}

#[component]
fn OtherBrands(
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
    use_list_scroll(brands.read().is_some());
    let is_country_open = use_signal(|| false);
    let export_path = build_export_path(BRANDS_PATH, build_sort_view, &controls);
    let export_path = add_view(&export_path, &market.find_view().unwrap_or_default());
    let hint = match find_shop_address(&(controls.search)()) {
        Some(_) => "No other brand fits",
        None => "No other brand fits. Write the address of a shop to follow it",
    };
    let lead = if has_followed {
        "More brands with ads in"
    } else {
        "Brands with ads in"
    };
    rsx! {
        section { class: "flex flex-col gap-1",
            MarketLine { controls, is_open: is_country_open, lead, is_title: true }
            match &*brands.read() {
                None => rsx! { LoadingRows {} },
                Some(Err(error)) => rsx! { ErrorText { error: error.clone() } },
                Some(Ok(page)) if page.data.is_empty() => rsx! {
                    div { class: "flex flex-col items-start gap-4 py-6",
                        p { class: "text-base text-muted-foreground", "{hint}" }
                        CountryButton { is_open: is_country_open }
                    }
                },
                Some(Ok(page)) => rsx! {
                    BrandRows { rows: page.data.iter().cloned().map(FollowedBrand::from).collect::<Vec<_>>(), state: FollowState::Open, on_change }
                    Pager { pagination: page.pagination.clone(), noun: "brands", on_change: move |target| controls.set_page(target) }
                    div { class: "hidden lg:block", ExportButton { path: export_path.clone(), name: "brands" } }
                },
            }
        }
    }
}
