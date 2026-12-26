use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::account_menu::ShowAccountRow;
use crate::layout::nav::is_entry_active;
use crate::layout::nav::list_main_entries;
use crate::layout::nav::list_section;
use crate::layout::nav::NavEntry;
use crate::layout::nav::NavSection;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowSidebar() -> Element {
    let route = use_route::<Route>();
    let is_team = use_session().is_team();
    let can_write = use_session().can_write() || is_team;
    rsx! {
        nav { class: "hidden w-60 shrink-0 flex-col gap-6 border-r border-border bg-background p-3 lg:flex", aria_label: "Main",
            Link { to: Route::Dashboard {}, class: "flex h-14 items-center gap-3 px-3 text-xl font-bold tracking-tight text-foreground",
                span { class: "text-brand", ShowIcon { name: IconName::Zap, class: "size-5 fill-current" } }
                "kilat"
            }
            div { class: "flex flex-1 flex-col gap-1 overflow-y-auto",
                for entry in list_main_entries(can_write) {
                    ShowNavItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
                }
                div { class: "flex-1" }
                if is_team {
                    ShowTeamLinks {}
                }
            }
            ShowAccountRow {}
        }
    }
}

#[component]
fn ShowNavItem(entry: NavEntry, is_active: bool) -> Element {
    let state = if is_active {
        "bg-muted font-semibold text-foreground"
    } else {
        "font-medium text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    rsx! {
        Link { to: entry.route.clone(), class: "flex h-11 items-center gap-3 rounded-lg px-3 text-base transition-colors {state}",
            ShowIcon { name: entry.icon, class: "size-5" }
            "{entry.label}"
        }
    }
}

#[component]
pub fn ShowTeamLinks() -> Element {
    let route = use_route::<Route>();
    rsx! {
        div { class: "flex flex-col gap-0.5",
            p { class: "px-3 pb-1 text-[0.8125rem] font-semibold text-muted-foreground", "Only our team sees this" }
            for entry in list_section(NavSection::Team) {
                ShowTeamLink { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
            }
        }
    }
}

#[component]
fn ShowTeamLink(entry: NavEntry, is_active: bool) -> Element {
    let state = if is_active {
        "bg-muted text-foreground"
    } else {
        "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    rsx! {
        Link { to: entry.route.clone(), class: "flex min-h-9 items-center rounded-lg px-3 text-sm transition-colors {state}", "{entry.label}" }
    }
}

#[component]
pub fn ShowBottomBar() -> Element {
    let route = use_route::<Route>();
    let session = use_session();
    let can_write = session.can_write() || session.is_team();
    rsx! {
        nav { class: "flex shrink-0 border-t border-border bg-background px-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] pt-2 lg:hidden", aria_label: "Main",
            for entry in list_main_entries(can_write) {
                ShowBottomItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
            }
        }
    }
}

#[component]
fn ShowBottomItem(entry: NavEntry, is_active: bool) -> Element {
    let state = if is_active {
        "font-bold text-foreground"
    } else {
        "font-medium text-muted-foreground"
    };
    rsx! {
        Link { to: entry.route.clone(), class: "flex h-14 min-w-0 flex-1 flex-col items-center justify-center gap-1 text-[min(0.8125rem,4.4vw)] {state}",
            ShowIcon { name: entry.icon, class: "size-6" }
            "{entry.label}"
        }
    }
}
