use dioxus::prelude::*;

use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::views::ad_filter::AdChoice;
use crate::views::country_sheet::ShowCountrySheet;
use crate::views::country_words::format_countries;
use crate::views::country_words::format_few_ads;
use crate::views::market::use_market;
use crate::views::paged_list::ListControls;

const FEW_ADS: i64 = 3;

#[component]
pub fn ShowMarketLine(
    controls: ListControls,
    is_open: Signal<bool>,
    #[props(default = "Ads in")] lead: &'static str,
    #[props(default)] is_title: bool,
) -> Element {
    let look = if is_title {
        "text-lg font-bold text-foreground"
    } else {
        "text-base text-muted-foreground"
    };
    let ListControls { mut page, .. } = controls;
    let chosen = (use_market().chosen)();
    let text = chosen.map(|countries| format!("{lead} {}", format_countries(&countries)));
    rsx! {
        div { class: "flex min-h-11 items-center justify-between gap-3 max-sm:-mt-2",
            if let Some(text) = text {
                p { class: look, role: if is_title { "heading" }, aria_level: if is_title { "2" }, "{text}" }
                button { class: "h-11 shrink-0 cursor-pointer text-base font-semibold text-foreground hover:underline", onclick: move |_| is_open.set(true), "Change" }
            }
        }
        if is_open() {
            ShowCountrySheet { on_close: move |()| is_open.set(false), on_save: move |_| { page.set(1); is_open.set(false); } }
        }
    }
}

#[component]
pub fn ShowFewAds(total: i64, is_open: Signal<bool>, controls: ListControls) -> Element {
    let chosen = use_market().list_chosen();
    if total == 0 || total >= FEW_ADS || chosen.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex flex-col items-start gap-3 rounded-lg bg-muted p-5",
            p { class: "text-base font-semibold text-foreground", "{format_few_ads(total, &chosen)}" }
            div { class: "flex flex-wrap gap-3",
                ShowCountryButton { is_open }
                ShowAllAdsButton { controls }
            }
        }
    }
}

#[component]
fn ShowAllAdsButton(controls: ListControls) -> Element {
    let choice = AdChoice::read(&(controls.source)(), &(controls.extra)());
    if !choice.is_narrow() {
        return rsx! {};
    }
    let all = choice.build_all();
    rsx! {
        ShowButton { variant: ButtonVariant::Outline, onclick: move |_| { controls.set_view(all.source.clone()); controls.set_extra(all.build_extra()); }, "Show all ads" }
    }
}

#[component]
pub fn ShowCountryButton(is_open: Signal<bool>) -> Element {
    let has_countries = !use_market().list_chosen().is_empty();
    rsx! {
        if has_countries {
            ShowButton { variant: ButtonVariant::Outline, onclick: move |_| is_open.set(true), "Choose another country" }
        }
    }
}
