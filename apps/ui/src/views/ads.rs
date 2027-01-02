use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::FittingAd;
use crate::api::early::use_is_loading;
use crate::api::page_counts::PageCounts;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_pile::use_page_pile;
use crate::ui::pager::ShowListTotal;
use crate::ui::pager::ShowPager;
use crate::views::ad_filter::is_market_wide;
use crate::views::ad_filter::AdChoice;
use crate::views::ad_filter::ShowAdFilterSheet;
use crate::views::ad_list::ShowAdRows;
use crate::views::ad_presets::ShowAdPresets;
use crate::views::brand_ads::filter_other_ads;
use crate::views::brand_ads::use_brand_ads;
use crate::views::brand_ads::ShowBrandAds;
use crate::views::country_words::find_countries;
use crate::views::country_words::format_countries;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::folders::link_words::is_ad_link;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::looking::ShowLastLooks;
use crate::views::looking::ShowLookStart;
use crate::views::market::use_market;
use crate::views::market_line::ShowFewAds;
use crate::views::market_line::ShowMarketLine;
use crate::views::market_list::use_market_list;
use crate::views::no_ads::ShowNoAds;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;

pub const ADS_PATH: &str = "/ads";
const DEFAULT_EXTRA: &str = "sort=running&media=all&min_days=30";
pub const START: ListStart = ListStart {
    view: ALL_SOURCES,
    extra: DEFAULT_EXTRA,
    build_route: build_ads_route,
};

pub fn build_brand_route(brand: &str) -> Route {
    let name = encode_query_value(brand);
    Route::Ads {
        list: ListQuery {
            extra: format!("sort=running&media=all&min_days=0&brand={name}"),
            ..ListQuery::default()
        },
    }
}

pub fn build_rival_route(brand: &str) -> Route {
    Route::Rival {
        name: brand.split('/').map(str::to_string).collect(),
    }
}

pub fn build_product_ads_route(id: &str) -> Route {
    Route::Ads {
        list: ListQuery {
            extra: format!("sort=running&media=all&min_days=0&product={id}"),
            ..ListQuery::default()
        },
    }
}

pub fn build_word_route(word: &str, country: &str) -> Route {
    Route::Ads {
        list: ListQuery {
            search: word.to_string(),
            extra: format!("sort=running&media=all&min_days=0&country={country}"),
            ..ListQuery::default()
        },
    }
}

fn is_first_view(controls: &ListControls) -> bool {
    let is_plain = (controls.source)() == ALL_SOURCES && (controls.extra)() == DEFAULT_EXTRA;
    is_plain && (controls.search)().trim().is_empty()
}

fn build_first_ads(controls: &ListControls, brand_ads: Vec<FittingAd>) -> Vec<FittingAd> {
    if is_first_view(controls) {
        return brand_ads;
    }
    Vec::new()
}

fn build_ads_route(list: ListQuery) -> Route {
    if !is_ad_link(&list.search) {
        return Route::Ads { list };
    }
    let list = ListQuery {
        search: list.search.trim().to_string(),
        ..ListQuery::default()
    };
    Route::AddAd { list }
}

fn open_link_page(list: ListQuery) {
    if is_ad_link(&list.search) {
        navigator().replace(build_ads_route(list));
    }
}

#[component]
pub fn ShowAds(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, START);
    let ads = use_market_list::<Ad>(ADS_PATH, controls, is_market_wide);
    let is_loading = use_is_loading(ads);
    let pile = use_page_pile(ads, Some(controls.key));
    let is_dim = is_loading && (controls.page)() == 1;
    let is_filter_open = use_signal(|| false);
    let is_country_open = use_signal(|| false);
    let is_wide = is_market_wide(&(controls.extra)());
    let brand_ads = use_brand_ads();
    let first = build_first_ads(&controls, brand_ads());
    let is_empty = matches!(&*ads.read(), Some(Ok(page)) if page.data.is_empty());
    let has_words = !(controls.search)().trim().is_empty();
    let can_look = !is_empty || !has_words;
    use_effect(move || open_link_page(list.clone()));
    rsx! {
        ShowAdTools { controls, is_loading, is_filter_open, is_country_open, is_wide, can_look }
        if !first.is_empty() {
            ShowBrandAds { ads: first.clone() }
        } else if is_wide && !has_words {
            ShowLastLooks {}
        }
        match &*ads.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(page)) if page.data.is_empty() => rsx! { ShowNoAds { controls, is_country_open } },
            Some(Ok(page)) => rsx! {
                if is_wide {
                    ShowFewAds { total: page.meta.total_count(), is_open: is_country_open, controls }
                }
                ShowListTotal { pagination: page.meta.clone(), noun: "ads" }
                ShowAdRows { owner: AdChoice::read(&(controls.source)(), &(controls.extra)()).brand, ads: filter_other_ads(pile.build_rows(page), &first), is_loading: is_dim }
                ShowPager { pagination: page.meta.clone(), noun: "ads", is_loading, on_change: move |target| controls.set_page(target) }
            },
        }
    }
}

#[component]
fn ShowAdTools(
    controls: ListControls,
    is_loading: bool,
    is_filter_open: Signal<bool>,
    is_country_open: Signal<bool>,
    is_wide: bool,
    can_look: bool,
) -> Element {
    let count = AdChoice::read(&(controls.source)(), &(controls.extra)()).count_changes();
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search by brand or text", is_loading,
            ShowFilterButton { count, onclick: move |()| is_filter_open.set(true) }
        }
        if is_filter_open() {
            ShowAdFilterSheet { controls, on_close: move |()| is_filter_open.set(false) }
        }
        ShowAdPresets { controls }
        if is_wide {
            ShowMarketLine { controls, is_open: is_country_open }
            if can_look {
                ShowLookStart { controls, is_country_open }
            }
        } else {
            ShowLimitChip { controls }
        }
    }
}

#[component]
fn ShowLimitChip(controls: ListControls) -> Element {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let known = (use_market().known)();
    let codes = choice.country.iter().flat_map(|codes| codes.split(','));
    let codes: Vec<String> = codes.map(str::to_string).collect();
    let place = find_countries(&codes, &known);
    let title = match (&choice.brand, &choice.product) {
        (_, Some(_)) => "Ads that lead to one product".to_string(),
        (Some(brand), None) => format!("Ads from {brand}"),
        (None, None) => format!("Ads in {}", format_countries(&place)),
    };
    let all = AdChoice {
        brand: None,
        product: None,
        country: None,
        ..choice
    };
    rsx! {
        div { class: "flex items-center justify-between gap-3",
            h2 { class: "text-lg font-bold text-foreground", "{title}" }
            button { class: "inline-flex h-11 cursor-pointer items-center gap-1 text-[0.9375rem] font-semibold text-foreground hover:underline", onclick: move |_| controls.set_extra(all.build_extra()),
                "All ads"
                ShowIcon { name: IconName::X, class: "size-4" }
            }
        }
    }
}

#[cfg(test)]
#[path = "ads_tests.rs"]
mod tests;
