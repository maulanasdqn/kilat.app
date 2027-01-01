#[path = "found_all.rs"]
pub mod found_all;

use dioxus::html::FormValue;
use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::folders::link_words::is_ad_link;
use crate::views::list_query::ListQuery;

const SEARCH_PATH: &str = "/explorer/search";
const WORDS_FIELD: &str = "q";
const PLACEHOLDER: &str = "Search ads, products and shops";

fn build_search_route(text: &str) -> Option<Route> {
    let search = text.trim().to_string();
    let list = ListQuery {
        search,
        ..ListQuery::default()
    };
    if is_ad_link(&list.search) {
        return Some(Route::Ads { list });
    }
    (!list.search.is_empty()).then_some(Route::FoundAll { list })
}

#[component]
pub fn ShowHomeSearch() -> Element {
    let navigator = use_navigator();
    rsx! {
        form {
            role: "search",
            action: SEARCH_PATH,
            method: "get",
            onsubmit: move |event| {
                event.prevent_default();
                let Some(FormValue::Text(text)) = event.get_first(WORDS_FIELD) else {
                    return;
                };
                if let Some(route) = build_search_route(&text) {
                    navigator.push(route);
                }
            },
            label { class: "flex h-14 items-center gap-3 rounded-2xl border border-border bg-card px-5 shadow-sm transition-colors focus-within:border-brand/60 focus-within:ring-4 focus-within:ring-brand/10",
                ShowIcon { name: IconName::Search, class: "size-5 text-muted-foreground" }
                input { r#type: "search", name: WORDS_FIELD, aria_label: PLACEHOLDER, class: "w-full bg-transparent text-lg outline-none placeholder:text-muted-foreground", placeholder: PLACEHOLDER }
            }
        }
    }
}

#[cfg(test)]
#[path = "home_search_tests.rs"]
mod tests;
