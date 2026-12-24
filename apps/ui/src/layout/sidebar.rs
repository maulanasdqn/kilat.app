use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::nav::is_entry_active;
use crate::layout::nav::list_nav_entries;
use crate::layout::nav::NavEntry;
use crate::layout::nav::NavSection;
use crate::route::Route;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn Sidebar() -> Element {
    let route = use_route::<Route>();
    let entries = list_nav_entries();
    let is_team = use_session().is_team();
    let (main, team): (Vec<NavEntry>, Vec<NavEntry>) = entries
        .into_iter()
        .partition(|entry| entry.section == NavSection::Main);
    rsx! {
        nav { class: "hidden w-24 flex-col items-center border-r border-border bg-background py-3 lg:flex",
            Brand {}
            div { class: "mt-4 flex w-full flex-1 flex-col items-center gap-1 overflow-y-auto px-2",
                for entry in main {
                    NavItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
                }
                if is_team {
                    div { class: "my-2 h-px w-8 bg-border" }
                    for entry in team {
                        NavItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
                    }
                }
            }
        }
    }
}

#[component]
fn Brand() -> Element {
    rsx! {
        Link { to: Route::Dashboard {}, class: "grid size-9 place-items-center rounded-lg border border-border bg-muted text-brand", title: "kilat.app",
            Icon { name: IconName::Zap, class: "size-4 fill-current" }
        }
    }
}

#[component]
fn NavItem(entry: NavEntry, is_active: bool) -> Element {
    let state = if is_active {
        "bg-muted text-foreground"
    } else {
        "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    let icon_state = if is_active { "text-brand" } else { "" };
    let is_team_page = entry.section == NavSection::Team;
    rsx! {
        Link {
            to: entry.route.clone(),
            class: "flex w-full cursor-pointer flex-col items-center gap-1 rounded-lg px-1 py-2 transition-colors {state}",
            Icon { name: entry.icon, class: if is_team_page { "size-4 {icon_state}" } else { "size-5 {icon_state}" } }
            span { class: "w-full truncate text-center text-[10px] leading-tight", "{entry.label}" }
        }
    }
}

#[component]
pub fn BottomBar() -> Element {
    let route = use_route::<Route>();
    let entries = list_nav_entries()
        .into_iter()
        .filter(|entry| entry.section == NavSection::Main);
    rsx! {
        nav { class: "flex shrink-0 border-t border-border bg-background px-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] pt-2 lg:hidden", aria_label: "Main",
            for entry in entries {
                BottomItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
            }
        }
    }
}

#[component]
fn BottomItem(entry: NavEntry, is_active: bool) -> Element {
    let state = if is_active {
        "font-bold text-foreground"
    } else {
        "font-medium text-muted-foreground"
    };
    rsx! {
        Link { to: entry.route.clone(), class: "flex h-14 flex-1 flex-col items-center justify-center gap-1 text-[13px] {state}",
            Icon { name: entry.icon, class: "size-6" }
            "{entry.label}"
        }
    }
}
