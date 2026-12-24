use std::mem::discriminant;

use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::views::list_query::ListQuery;

const TABS: [(&str, IconName); 4] = [
    ("Shops", IconName::Store),
    ("Products", IconName::ShoppingBag),
    ("Ads", IconName::Megaphone),
    ("Advertisers", IconName::Briefcase),
];

fn build_tab_route(label: &str) -> Route {
    match label {
        "Products" => Route::Products {
            list: ListQuery::default(),
        },
        "Ads" => Route::Ads {
            list: ListQuery::default(),
        },
        "Advertisers" => Route::Advertisers {
            list: ListQuery::default(),
        },
        _ => Route::Shops {
            list: ListQuery::default(),
        },
    }
}

#[component]
pub fn ExplorerHeader(#[props(default)] children: Element) -> Element {
    let route = use_route::<Route>();
    rsx! {
        div { class: "grid grid-cols-1 items-center gap-3 md:grid-cols-[1fr_auto_1fr]",
            div { class: "hidden md:block" }
            div { class: "flex flex-wrap items-center justify-center gap-1 rounded-lg border border-border bg-muted/40 p-1",
                for (label, icon) in TABS {
                    ExplorerTab { key: "{label}", label, icon, is_active: discriminant(&build_tab_route(label)) == discriminant(&route) }
                }
            }
            div { class: "flex justify-end gap-2", {children} }
        }
    }
}

#[component]
fn ExplorerTab(label: &'static str, icon: IconName, is_active: bool) -> Element {
    let state = if is_active {
        "bg-background text-foreground shadow-sm"
    } else {
        "text-muted-foreground hover:text-foreground"
    };
    rsx! {
        Link { to: build_tab_route(label), class: "inline-flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1.5 text-sm font-medium transition-colors {state}",
            Icon { name: icon, class: if is_active { "size-4 text-brand" } else { "size-4" } }
            "{label}"
        }
    }
}
