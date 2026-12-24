use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_lower_start;
use crate::views::list_query::find_extra_value;
use crate::views::market::use_market;
use crate::views::paged_list::encode_query_value;
use crate::views::paged_list::ListControls;
use crate::views::shop_words::join_words;

const SELLS: &str = "sells";
const NICHE: &str = "niche";
const ALL_TYPES: &str = "all";
const BRAND_VIEW: &str = "for_brand=true";
const SHOWN_TYPES: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShopType {
    Brand,
    All,
    One(String),
}

impl ShopType {
    pub fn read(extra: &str) -> Self {
        let found = find_extra_value(extra, SELLS).or_else(|| find_extra_value(extra, NICHE));
        match found {
            None => Self::Brand,
            Some(name) if name == ALL_TYPES => Self::All,
            Some(name) => Self::One(name),
        }
    }

    pub fn build_extra(&self) -> String {
        match self {
            Self::Brand => String::new(),
            Self::All => format!("{SELLS}={ALL_TYPES}"),
            Self::One(name) => format!("{SELLS}={}", encode_query_value(name)),
        }
    }

    pub fn build_view(&self, search: &str) -> String {
        match self {
            Self::Brand if search.trim().is_empty() => BRAND_VIEW.to_string(),
            Self::Brand | Self::All => String::new(),
            Self::One(_) => self.build_extra(),
        }
    }

    pub fn format_title(&self, search: &str, brand_types: &[String]) -> String {
        let search = search.trim();
        match self {
            Self::One(name) => format!("Shops that sell {}", format_lower_start(name)),
            _ if !search.is_empty() => format!("Shops with “{search}”"),
            Self::All => "All shops".to_string(),
            Self::Brand => format_brand_title(brand_types),
        }
    }
}

fn format_brand_title(types: &[String]) -> String {
    if types.is_empty() {
        return "All shops".to_string();
    }
    if types.len() > SHOWN_TYPES {
        return "Shops that sell what you sell".to_string();
    }
    let names: Vec<String> = types.iter().map(|name| format_lower_start(name)).collect();
    format!("Shops that sell {}", join_words(&names))
}

pub fn list_types(brand_types: &[String], known: Vec<String>) -> Vec<(ShopType, String)> {
    let mut rows = Vec::new();
    if !brand_types.is_empty() {
        rows.push((ShopType::Brand, "What you sell".to_string()));
    }
    rows.push((ShopType::All, "All shops".to_string()));
    let others = known.into_iter().filter(|name| !brand_types.contains(name));
    let names = brand_types.iter().cloned().chain(others);
    rows.extend(names.map(|name| (ShopType::One(name.clone()), name)));
    rows
}

#[component]
pub fn ShowTypeSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let types = (use_market().types)();
    let known = use_api(|| fetch_json::<Vec<String>>("/brand/types"));
    let known = known.read().clone().and_then(Result::ok);
    let mut selected = ShopType::read(&(controls.extra)());
    if types.is_empty() && selected == ShopType::Brand {
        selected = ShopType::All;
    }
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex items-end justify-center bg-black/60 sm:items-center", onclick: move |_| on_close.call(()),
            div { class: "flex max-h-[80dvh] w-full flex-col rounded-t-2xl bg-background px-5 pb-6 pt-4 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "What the shop sells", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-3",
                    h2 { class: "text-xl font-bold text-foreground", "What the shop sells" }
                    button { r#type: "button", class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| on_close.call(()), ShowIcon { name: IconName::X } }
                }
                div { class: "min-h-0 divide-y divide-border overflow-y-auto",
                    for (choice, label) in list_types(&types, known.unwrap_or_default()) {
                        ShowTypeRow { key: "{label}", label, is_selected: choice == selected, onclick: move |()| { controls.set_extra(choice.build_extra()); on_close.call(()); } }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowTypeRow(label: String, is_selected: bool, onclick: EventHandler<()>) -> Element {
    rsx! {
        button { r#type: "button", class: "flex min-h-14 w-full cursor-pointer items-center justify-between gap-3 text-left text-base text-foreground hover:bg-muted", class: if is_selected { "font-semibold" }, aria_pressed: is_selected, onclick: move |_| onclick.call(()),
            "{label}"
            if is_selected { ShowIcon { name: IconName::Check, class: "size-5" } }
        }
    }
}

#[cfg(test)]
#[path = "shop_type_tests.rs"]
mod tests;
