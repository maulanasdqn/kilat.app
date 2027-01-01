use std::mem::discriminant;

use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::browser::show_open_link;
use crate::layout::ShowAccountButton;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::list_query::ListQuery;
use crate::views::paged_list::ListControls;

const TABS: [&str; 6] = ["Ads", QUESTIONS, "Products", "Shops", "Brands", SAVED];
const QUESTIONS: &str = "Questions";
const SAVED: &str = "Saved";

fn build_tab_route(label: &str, search: &str) -> Route {
    let list = ListQuery {
        search: search.to_string(),
        ..ListQuery::default()
    };
    match label {
        "Products" => Route::Products { list },
        "Shops" => Route::Shops { list },
        QUESTIONS => Route::Questions { list },
        SAVED => Route::Folders {},
        "Brands" => Route::Brands { list },
        _ => Route::Ads { list },
    }
}

#[component]
pub fn ShowDiscoverHeader(
    controls: ListControls,
    placeholder: &'static str,
    is_loading: bool,
    #[props(default)] children: Element,
) -> Element {
    let ListControls {
        mut search,
        mut page,
        ..
    } = controls;
    rsx! {
        div { class: "flex flex-col gap-5",
            div { class: "flex flex-col gap-5 lg:flex-row lg:items-center lg:justify-between",
                ShowDiscoverTitle {}
                div { class: "flex flex-wrap gap-2 lg:w-[30rem]",
                    label { class: "flex h-12 min-w-0 flex-[1_1_11rem] items-center gap-3 rounded-lg border border-foreground/40 bg-card px-4 focus-within:border-primary",
                        ShowIcon { name: if is_loading { IconName::Loader } else { IconName::Search }, class: if is_loading { "animate-spin text-muted-foreground" } else { "text-muted-foreground" } }
                        input { class: "w-full min-w-0 bg-transparent text-base text-foreground outline-none placeholder:text-muted-foreground", r#type: "search", aria_label: placeholder, placeholder, value: "{search}",
                            oninput: move |event| { search.set(event.value()); page.set(1); }
                        }
                    }
                    {children}
                }
            }
            ShowDiscoverTabs {}
        }
    }
}

#[component]
pub fn ShowDiscoverTop() -> Element {
    rsx! {
        div { class: "flex flex-col gap-5",
            ShowDiscoverTitle {}
            ShowDiscoverTabs {}
        }
    }
}

#[component]
fn ShowDiscoverTitle() -> Element {
    let is_saved = matches!(use_route::<Route>(), Route::Folders {});
    let line = if is_saved {
        "underline underline-offset-8"
    } else {
        "hover:underline"
    };
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-x-4",
            h1 { class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "Discover" }
            div { class: "flex items-center gap-4 lg:hidden",
                Link { to: Route::Folders {}, class: "inline-flex h-11 items-center text-base font-semibold text-foreground {line}", "{SAVED}" }
                ShowAccountButton {}
            }
        }
    }
}

#[component]
fn ShowDiscoverTabs() -> Element {
    let route = use_route::<Route>();
    let has_questions = use_session()
        .person()
        .is_some_and(|person| person.has_questions());
    use_effect(|| show_open_link("discover-tabs"));
    let search = match &route {
        Route::FoundAll { list } => list.search.clone(),
        _ => String::new(),
    };
    let tabs = TABS
        .into_iter()
        .filter(move |label| has_questions || *label != QUESTIONS);
    rsx! {
        nav { class: "-mx-4 flex gap-1.5 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:px-0", id: "discover-tabs", aria_label: "Discover",
            for label in tabs {
                ShowDiscoverTab { key: "{label}", label, search: search.clone(), is_active: discriminant(&build_tab_route(label, "")) == discriminant(&route) }
            }
        }
    }
}

#[component]
fn ShowDiscoverTab(label: &'static str, search: String, is_active: bool) -> Element {
    let state = if is_active {
        "bg-primary text-primary-foreground"
    } else {
        "bg-muted text-foreground hover:bg-muted/70"
    };
    let place = if label == SAVED {
        "hidden lg:inline-flex"
    } else {
        "inline-flex"
    };
    rsx! {
        Link { to: build_tab_route(label, &search), aria_current: is_active.then_some("page"), class: "{place} h-11 shrink-0 items-center rounded-full px-3 text-[0.9375rem] sm:px-4 font-semibold {state}", "{label}" }
    }
}
