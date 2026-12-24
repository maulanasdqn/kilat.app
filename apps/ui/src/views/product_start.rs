use dioxus::prelude::*;

use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::market::add_view;
use crate::views::paged_list::ListControls;
use crate::views::paged_list::ALL_SOURCES;

const BRAND_VIEW: &str = "for_brand=true";

pub fn add_brand_view(path: &str, search: &str) -> String {
    let view = if search.trim().is_empty() {
        BRAND_VIEW
    } else {
        ""
    };
    add_view(path, view)
}

#[component]
pub fn ShowNoProducts(controls: ListControls) -> Element {
    let has_search = !(controls.search)().trim().is_empty();
    let has_filter = !(controls.extra)().is_empty() || (controls.source)() != ALL_SOURCES;
    if has_search || has_filter {
        return rsx! {
            div { class: "py-10",
                p { class: "text-lg font-bold text-foreground", "No product fits" }
                p { class: "text-muted-foreground", "Try fewer words, or change the filter." }
            }
        };
    }
    rsx! {
        div { class: "flex flex-col items-start gap-4 py-10",
            p { class: "text-lg font-bold text-foreground", "Follow a shop to see what climbs there" }
            Link { to: Route::Shops { list: ListQuery::default() }, class: "inline-flex h-12 items-center rounded-lg bg-primary px-5 text-base font-semibold text-primary-foreground hover:bg-primary/85", "Find a shop" }
        }
    }
}

#[cfg(test)]
#[path = "product_start_tests.rs"]
mod tests;
