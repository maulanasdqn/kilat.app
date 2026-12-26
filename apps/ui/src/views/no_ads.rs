use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::client::fetch_json;
use crate::api::page_counts::PageCounts;
use crate::api::session::use_api;
use crate::api::types::Page;
use crate::route::Route;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::views::ad_filter::is_market_wide;
use crate::views::ad_filter::AdChoice;
use crate::views::ad_filter::ANY_TIME;
use crate::views::country_words::format_countries;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::looking::ShowLookStart;
use crate::views::market::add_view;
use crate::views::market::use_market;
use crate::views::market_line::ShowCountryButton;
use crate::views::paged_list::ListControls;

fn format_young_ads(count: i64) -> String {
    let ads = format_noun_count(count, "ad");
    let verb = if count == 1 { "runs" } else { "run" };
    format!("{ads} {verb} for a shorter time than your filter allows")
}

fn build_wide_choice(controls: &ListControls) -> Option<AdChoice> {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    (choice.days != ANY_TIME).then(|| AdChoice {
        days: ANY_TIME.to_string(),
        ..choice
    })
}

#[component]
pub fn ShowNoAds(controls: ListControls, is_country_open: Signal<bool>) -> Element {
    let is_wide = is_market_wide(&(controls.extra)());
    let has_words = !(controls.search)().trim().is_empty();
    let chosen = use_market().list_chosen();
    let title = if chosen.is_empty() || !is_wide {
        "No ad fits".to_string()
    } else {
        format!("No ad fits in {}", format_countries(&chosen))
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4 py-10",
            p { class: "text-lg font-bold text-foreground", "{title}" }
            if let Some(choice) = build_wide_choice(&controls) {
                ShowYoungAds { controls, choice }
            }
            if is_wide {
                if has_words {
                    ShowLookStart { controls, is_country_open, is_main: true }
                }
                ShowCountryButton { is_open: is_country_open }
            }
            if has_words {
                p { class: "text-base leading-6 text-muted-foreground",
                    "Did you see it on your phone? "
                    Link { to: Route::AddAd { list: ListQuery::default() }, class: "font-semibold text-foreground underline underline-offset-4", "Add the ad" }
                }
            }
        }
    }
}

#[component]
fn ShowYoungAds(controls: ListControls, choice: AdChoice) -> Element {
    let market = use_market();
    let extra = choice.build_extra();
    let found = use_api(move || {
        let path = choice.build_count_path(&(controls.search)());
        let view = market.find_view().unwrap_or_default();
        let path = if is_market_wide(&(controls.extra)()) {
            add_view(&path, &view)
        } else {
            path
        };
        async move { fetch_json::<Page<Ad>>(&path).await }
    });
    let count = match &*found.read() {
        Some(Ok(page)) => page.meta.total_count(),
        _ => 0,
    };
    if count == 0 {
        return rsx! {};
    }
    let ads = format_noun_count(count, "ad");
    rsx! {
        p { class: "text-base text-muted-foreground", "{format_young_ads(count)}" }
        ShowButton { variant: ButtonVariant::Outline, onclick: move |_| controls.set_extra(extra.clone()), "Show {ads} of any age" }
    }
}

#[cfg(test)]
#[path = "no_ads_tests.rs"]
mod tests;
