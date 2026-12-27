use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::account_menu::ShowAccountRow;
use crate::layout::nav::is_entry_active;
use crate::layout::nav::list_bottom_entries;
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
        nav { class: "hidden w-[5.5rem] shrink-0 flex-col items-center gap-5 border-r border-border bg-background px-2 py-4 lg:flex", aria_label: "Main",
            Link { to: Route::Dashboard {}, class: "motion-press flex size-11 items-center justify-center rounded-xl bg-bolt text-[#141414] shadow-[0_0_24px_-8px] shadow-bolt", aria_label: "kilat home",
                ShowIcon { name: IconName::Zap, class: "size-5 fill-current" }
            }
            div { class: "flex w-full flex-1 flex-col items-center gap-1 overflow-y-auto",
                for entry in list_main_entries(can_write) {
                    ShowRailItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
                }
                div { class: "flex-1" }
                if is_team {
                    ShowTeamRail {}
                }
            }
            ShowAccountRow {}
        }
    }
}

#[component]
fn ShowRailItem(entry: NavEntry, is_active: bool) -> Element {
    let (pill, text) = if is_active {
        ("bg-muted text-brand", "text-foreground")
    } else {
        (
            "text-muted-foreground group-hover:bg-muted/60 group-hover:text-foreground",
            "text-muted-foreground group-hover:text-foreground",
        )
    };
    rsx! {
        Link { to: entry.route.clone(), class: "group flex w-full flex-col items-center gap-1 rounded-xl py-1 text-center text-[0.6875rem] font-medium outline-none transition-colors focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring {text}", aria_current: if is_active { "page" },
            span { class: "flex h-9 w-12 items-center justify-center rounded-xl transition-colors {pill}",
                ShowIcon { name: entry.icon, class: "size-5" }
            }
            "{entry.label}"
        }
    }
}

#[component]
fn ShowTeamRail() -> Element {
    let route = use_route::<Route>();
    rsx! {
        div { class: "flex w-full flex-col items-center gap-1 border-t border-border pt-3",
            p { class: "pb-1 text-[0.625rem] font-semibold uppercase tracking-[0.12em] text-muted-foreground", "Team" }
            for entry in list_section(NavSection::Team) {
                ShowRailItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry }
            }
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
            for entry in list_bottom_entries(can_write) {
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
