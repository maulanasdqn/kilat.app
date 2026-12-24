use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::nav::is_entry_active;
use crate::layout::nav::list_nav_entries;
use crate::layout::nav::NavEntry;
use crate::layout::nav::NavSection;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowSidebar(is_drawer_open: Signal<bool>) -> Element {
    let route = use_route::<Route>();
    let drawer = if is_drawer_open() {
        "translate-x-0"
    } else {
        "-translate-x-full lg:translate-x-0"
    };
    let entries = list_nav_entries();
    let (main, tools): (Vec<NavEntry>, Vec<NavEntry>) = entries
        .into_iter()
        .partition(|entry| entry.section == NavSection::Main);
    rsx! {
        nav { class: "bg-background fixed inset-y-0 left-0 z-40 flex w-24 flex-col items-center border-r border-border py-3 transition-transform duration-300 lg:static {drawer}",
            ShowBrand {}
            div { class: "mt-4 flex w-full flex-1 flex-col items-center gap-1 overflow-y-auto px-2",
                for entry in main {
                    ShowNavItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry, is_drawer_open }
                }
                div { class: "my-2 h-px w-8 bg-border" }
                for entry in tools {
                    ShowNavItem { key: "{entry.label}", is_active: is_entry_active(&entry, &route), entry, is_drawer_open }
                }
            }
            ShowStatusDot {}
        }
    }
}

#[component]
fn ShowBrand() -> Element {
    rsx! {
        Link { to: Route::Dashboard {}, class: "grid size-9 place-items-center rounded-lg border border-border bg-muted text-brand", title: "kilat.app",
            ShowIcon { name: IconName::Zap, class: "size-4 fill-current" }
        }
    }
}

#[component]
fn ShowNavItem(entry: NavEntry, is_active: bool, is_drawer_open: Signal<bool>) -> Element {
    let state = if is_active {
        "bg-muted text-foreground"
    } else {
        "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    let icon_state = if is_active { "text-brand" } else { "" };
    let is_tool = entry.section == NavSection::Tools;
    rsx! {
        Link {
            to: entry.route.clone(),
            class: "flex w-full cursor-pointer flex-col items-center gap-1 rounded-lg px-1 py-2 transition-colors {state}",
            onclick: move |_| is_drawer_open.set(false),
            ShowIcon { name: entry.icon, class: if is_tool { "size-4 {icon_state}" } else { "size-5 {icon_state}" } }
            span { class: "w-full truncate text-center text-[10px] leading-tight", "{entry.label}" }
        }
    }
}

#[component]
fn ShowStatusDot() -> Element {
    let connection = use_session().current();
    let access = match (connection.has_api_key(), connection.has_admin_key()) {
        (_, true) => "Live data with the admin key",
        (true, false) => "Live data with your own API key",
        (false, false) => "Live data on the research tenant",
    };
    rsx! {
        Link { to: Route::Settings {}, class: "mt-2 flex flex-col items-center gap-1 text-[10px] text-muted-foreground hover:text-foreground", title: "{access}",
            span { class: "size-2 rounded-full bg-success" }
            "Live"
        }
    }
}
