use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::route::Route;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::pager::ShowPager;
use crate::views::ad_filter::is_market_wide;
use crate::views::ad_filter::AdChoice;
use crate::views::ad_filter::ShowAdFilterSheet;
use crate::views::ad_filter::ANY_TIME;
use crate::views::ad_list::ShowAdGrid;
use crate::views::country_words::find_countries;
use crate::views::country_words::format_countries;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::filter_sheet::ShowFilterButton;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::use_list_scroll;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::looking::ShowLookStart;
use crate::views::market::use_market;
use crate::views::market_line::ShowCountryButton;
use crate::views::market_line::ShowFewAds;
use crate::views::market_line::ShowMarketLine;
use crate::views::market_list::use_market_list;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;

const ADS_PATH: &str = "/ads";
const DEFAULT_EXTRA: &str = "sort=running&media=all&min_days=30";

pub fn build_brand_route(brand: &str) -> Route {
    let name = encode_query_value(brand);
    Route::Ads {
        list: ListQuery {
            extra: format!("sort=running&media=all&min_days=0&brand={name}"),
            ..ListQuery::default()
        },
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

#[component]
pub fn ShowAds(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: ALL_SOURCES,
            extra: DEFAULT_EXTRA,
            build_route: |list| Route::Ads { list },
        },
    );
    let ads = use_market_list::<Ad>(ADS_PATH, controls, is_market_wide);
    use_list_scroll(ads.read().is_some());
    let is_loading = matches!(ads.state()(), UseResourceState::Pending);
    let mut is_filter_open = use_signal(|| false);
    let is_country_open = use_signal(|| false);
    let is_wide = is_market_wide(&(controls.extra)());
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search by brand or text", is_loading,
            ShowFilterButton { onclick: move |()| is_filter_open.set(true) }
        }
        if is_filter_open() {
            ShowAdFilterSheet { controls, on_close: move |()| is_filter_open.set(false) }
        }
        if is_wide {
            ShowMarketLine { controls, is_open: is_country_open }
            ShowLookStart { controls, is_country_open }
        } else {
            ShowLimitChip { controls }
        }
        match &*ads.read() {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(page)) if page.data.is_empty() => rsx! { ShowNoAds { controls, is_country_open } },
            Some(Ok(page)) => rsx! {
                if is_wide {
                    ShowFewAds { total: page.pagination.total, is_open: is_country_open }
                }
                div { class: if is_loading { "opacity-60 transition-opacity" } else { "transition-opacity" },
                    ShowAdGrid { key: "{page.pagination.page}", ads: page.data.clone() }
                }
                ShowPager { pagination: page.pagination.clone(), noun: "ads", on_change: move |target| controls.set_page(target) }
            },
        }
    }
}

#[component]
fn ShowLimitChip(controls: ListControls) -> Element {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let known = (use_market().known)();
    let place = find_countries(choice.country.as_slice(), &known);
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
            button { class: "inline-flex h-11 cursor-pointer items-center gap-1 text-[15px] font-semibold text-foreground hover:underline", onclick: move |_| controls.set_extra(all.build_extra()),
                "All ads"
                ShowIcon { name: IconName::X, class: "size-4" }
            }
        }
    }
}

#[component]
fn ShowNoAds(controls: ListControls, is_country_open: Signal<bool>) -> Element {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    let is_limited = choice.days != ANY_TIME;
    let chosen = use_market().list_chosen();
    let title = if chosen.is_empty() || !is_market_wide(&(controls.extra)()) {
        "No ad fits".to_string()
    } else {
        format!("No ad fits in {}", format_countries(&chosen))
    };
    let wide = AdChoice {
        days: ANY_TIME.to_string(),
        ..choice
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4 py-10",
            p { class: "text-lg font-bold text-foreground", "{title}" }
            if is_limited {
                p { class: "text-muted-foreground", "Your filter hides new ads." }
                ShowButton { variant: ButtonVariant::Outline, onclick: move |_| controls.set_extra(wide.build_extra()), "Show ads of any age" }
            } else {
                p { class: "text-muted-foreground", "Try fewer words, or change the filter." }
            }
            if is_market_wide(&(controls.extra)()) {
                ShowCountryButton { is_open: is_country_open }
            }
        }
    }
}

#[cfg(test)]
#[path = "ads_tests.rs"]
mod tests;
