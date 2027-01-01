use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::CountriesRequest;
use crate::api::brand_types::Country;
use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::list_memory::delete_list_memory;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::toast::use_toasts;
use crate::views::country_words::format_country_action;
use crate::views::country_words::list_country_matches;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::market::Market;
use crate::views::market::BRAND_PATH;

const MAX_COUNTRIES: usize = 3;

fn sort_shipped_first(countries: &[Country], shipped: &[String]) -> (Vec<Country>, Vec<Country>) {
    let rows = countries.iter().cloned();
    rows.partition(|country| shipped.contains(&country.code))
}

fn list_chosen_first(market: Market) -> Vec<Country> {
    let mut countries = market.list_chosen();
    for country in (market.known)() {
        if !countries.contains(&country) {
            countries.push(country);
        }
    }
    countries
}

fn set_picked(picked: &mut Vec<Country>, country: Country) {
    if picked.contains(&country) {
        picked.retain(|other| *other != country);
    } else if picked.len() < MAX_COUNTRIES {
        picked.push(country);
    }
}

#[component]
pub fn ShowCountrySheet(on_save: EventHandler<Brand>, on_close: EventHandler<()>) -> Element {
    let mut market = use_market();
    let toasts = use_toasts();
    let picked = use_signal(|| market.list_chosen());
    let mut is_saving = use_signal(|| false);
    let save = move |_| {
        if is_saving() {
            return;
        }
        is_saving.set(true);
        let countries = picked().into_iter().map(|country| country.code).collect();
        spawn(async move {
            let body = CountriesRequest { countries };
            match update_json::<_, Brand>("/brand/countries", &body).await {
                Ok(brand) => {
                    delete_list_memory();
                    market.chosen.set(Some(brand.countries.clone()));
                    on_save.call(brand);
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_saving.set(false);
        });
    };
    rsx! {
        ShowSheet { label: "Where do your buyers live?", place: SheetPlace::Side, on_close,
            div { class: "relative flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 py-6",
                button { class: "inline-flex h-11 cursor-pointer items-center self-start text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()), "Close" }
                div { class: "flex flex-col gap-1",
                    h2 { class: "text-[1.75rem] font-bold leading-[2.125rem] tracking-tight text-foreground", "Where do your buyers live?" }
                    p { class: "text-base text-muted-foreground", "We show the ads that run there. Choose up to {MAX_COUNTRIES} countries" }
                }
                ShowCountryChoice { picked }
            }
            div { class: "border-t border-border px-5 pb-6 pt-3",
                button { class: "h-13 w-full cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", onclick: save, "{format_country_action(&picked())}" }
            }
        }
    }
}

#[component]
fn ShowCountryChoice(picked: Signal<Vec<Country>>) -> Element {
    let brand = use_api(|| fetch_json::<Brand>(BRAND_PATH));
    let answer = brand.read();
    let Some(found) = answer.as_ref() else {
        return rsx! { ShowLoadingRows {} };
    };
    let shipped = found.as_ref().map(|brand| brand.ship_countries.clone());
    rsx! { ShowCountryRows { picked, shipped: shipped.unwrap_or_default() } }
}

#[component]
fn ShowCountryRows(picked: Signal<Vec<Country>>, shipped: Vec<String>) -> Element {
    let market = use_market();
    let countries = use_hook(|| list_chosen_first(market));
    let mut search = use_signal(String::new);
    let rows = list_country_matches(&countries, &search());
    let is_empty = rows.is_empty();
    let (near, rest) = sort_shipped_first(&rows, &shipped);
    let is_full = picked.read().len() == MAX_COUNTRIES;
    rsx! {
        input { class: "h-12 w-full shrink-0 rounded-lg border border-foreground/40 bg-card px-4 text-base text-foreground outline-none placeholder:text-muted-foreground focus:border-primary", r#type: "search", aria_label: "Search for a country", placeholder: "Search for a country", value: "{search}", oninput: move |event| search.set(event.value()) }
        if is_full {
            p { class: "text-[0.9375rem] text-muted-foreground", "You chose {MAX_COUNTRIES} countries. Remove one to choose another" }
        }
        if is_empty {
            p { class: "text-base text-muted-foreground", "No country has this name" }
        }
        if !near.is_empty() {
            ShowCountryGroup { title: "Your shop sends to these countries", countries: near, picked }
        }
        if !rest.is_empty() {
            ShowCountryGroup { title: if shipped.is_empty() { "Countries" } else { "Other countries" }, has_title: !shipped.is_empty(), countries: rest, picked }
        }
    }
}

#[component]
fn ShowCountryGroup(
    title: String,
    #[props(default = true)] has_title: bool,
    countries: Vec<Country>,
    mut picked: Signal<Vec<Country>>,
) -> Element {
    let is_full = picked.read().len() == MAX_COUNTRIES;
    rsx! {
        div { role: "group", aria_label: "{title}",
            if has_title {
                h3 { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{title}" }
            }
            div { class: "divide-y divide-border",
                for country in countries {
                    ShowCountryRow { key: "{country.code}", country: country.clone(), is_picked: picked.read().contains(&country), is_full,
                        on_pick: move |country| set_picked(&mut picked.write(), country)
                    }
                }
            }
        }
    }
}

#[component]
fn ShowCountryRow(
    country: Country,
    is_picked: bool,
    is_full: bool,
    on_pick: EventHandler<Country>,
) -> Element {
    let name = country.name.clone();
    rsx! {
        button { class: "flex min-h-14 w-full cursor-pointer items-center justify-between gap-3 py-3 text-left text-base font-semibold text-foreground disabled:cursor-default disabled:text-muted-foreground",
            aria_pressed: is_picked, disabled: is_full && !is_picked, onclick: move |_| on_pick.call(country.clone()),
            "{name}"
            if is_picked { ShowIcon { name: IconName::Check, class: "size-5 shrink-0" } }
        }
    }
}

#[cfg(test)]
#[path = "country_sheet_tests.rs"]
mod tests;
