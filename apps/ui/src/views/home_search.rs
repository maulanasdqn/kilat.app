use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::list_query::ListQuery;

fn build_search_route(text: &str) -> Option<Route> {
    let search = text.trim().to_string();
    let list = ListQuery {
        search,
        ..ListQuery::default()
    };
    (!list.search.is_empty()).then_some(Route::Ads { list })
}

#[component]
pub fn ShowHomeSearch() -> Element {
    let mut text = use_signal(String::new);
    let navigator = use_navigator();
    rsx! {
        form {
            role: "search",
            onsubmit: move |event| {
                event.prevent_default();
                if let Some(route) = build_search_route(&text.peek()) {
                    navigator.push(route);
                }
            },
            label { class: "flex h-12 items-center gap-3 rounded-lg border border-border bg-card px-4 focus-within:border-primary/50",
                ShowIcon { name: IconName::Search, class: "size-5 text-muted-foreground" }
                input { r#type: "search", aria_label: "Search ads, products and shops", class: "w-full bg-transparent text-base outline-none placeholder:text-muted-foreground", placeholder: "Search ads, products and shops", value: "{text}",
                    oninput: move |event| text.set(event.value()),
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "home_search_tests.rs"]
mod tests;
