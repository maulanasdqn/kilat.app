use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::nav::list_nav_entries;
use crate::layout::nav::NavEntry;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn Sidebar(is_collapsed: Signal<bool>, is_drawer_open: Signal<bool>) -> Element {
    let width = if is_collapsed() { "lg:w-20" } else { "lg:w-64" };
    let drawer = if is_drawer_open() {
        "translate-x-0"
    } else {
        "-translate-x-full lg:translate-x-0"
    };
    rsx! {
        nav { class: "bg-background fixed inset-y-0 left-0 z-40 flex w-64 flex-col border-r border-border transition-all duration-300 lg:static {width} {drawer}",
            Brand { is_collapsed: is_collapsed() }
            div { class: "flex-1 space-y-1 overflow-y-auto p-3",
                for entry in list_nav_entries() {
                    NavItem { key: "{entry.label}", entry, is_collapsed: is_collapsed(), is_drawer_open }
                }
            }
            StatusCard { is_collapsed: is_collapsed() }
            CollapseButton { is_collapsed }
        }
    }
}

#[component]
fn Brand(is_collapsed: bool) -> Element {
    rsx! {
        div { class: "flex h-14 items-center gap-2.5 border-b border-border px-4",
            div { class: "grid size-7 shrink-0 place-items-center rounded-md border border-border bg-muted text-brand",
                Icon { name: IconName::Zap, class: "size-4 fill-current" }
            }
            if !is_collapsed {
                div { class: "animate-in fade-in",
                    p { class: "text-base font-semibold tracking-tight", "kilat.app" }
                    p { class: "text-[11px] text-muted-foreground", "Sales, ads and video" }
                }
            }
        }
    }
}

#[component]
fn NavItem(entry: NavEntry, is_collapsed: bool, is_drawer_open: Signal<bool>) -> Element {
    let base = "group relative flex items-center gap-3 rounded-md px-2.5 py-1.5 text-sm text-muted-foreground transition-colors hover:bg-muted hover:text-foreground";
    let active = "nav-active";
    let label = entry.label;
    rsx! {
        Link {
            to: entry.route.clone(),
            class: base,
            active_class: active,
            onclick: move |_| is_drawer_open.set(false),
            Icon { name: entry.icon, class: "size-4" }
            if is_collapsed {
                span { class: "pointer-events-none absolute left-full ml-3 rounded-md bg-foreground px-2 py-1 text-xs text-background opacity-0 transition-opacity group-hover:opacity-100",
                    "{label}"
                }
            } else {
                span { "{label}" }
            }
        }
    }
}

#[component]
fn StatusCard(is_collapsed: bool) -> Element {
    let connection = use_session().current();
    if is_collapsed {
        return rsx! {};
    }
    let host = if connection.has_api_key() {
        connection
            .api_url
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .to_string()
    } else {
        "Shared access, no key".to_string()
    };
    let (dot, title) = ("bg-success", "Live data");
    let access = match (connection.has_api_key(), connection.has_admin_key()) {
        (_, true) => "With the admin key",
        (true, false) => "Own API key",
        (false, false) => "Research tenant",
    };
    rsx! {
        div { class: "m-3 rounded-md border border-border p-3",
            div { class: "flex items-center gap-2 text-xs font-medium text-foreground",
                span { class: "size-2 rounded-full {dot}" }
                "{title}"
            }
            p { class: "mt-1 truncate text-[11px] text-muted-foreground", "{host}" }
            p { class: "text-[11px] text-muted-foreground", "{access}" }
        }
    }
}

#[component]
fn CollapseButton(is_collapsed: Signal<bool>) -> Element {
    let icon = if is_collapsed() {
        IconName::ChevronRight
    } else {
        IconName::ChevronLeft
    };
    rsx! {
        button {
            class: "hidden lg:flex items-center justify-center gap-2 border-t border-border p-3 text-xs text-muted-foreground hover:text-foreground transition-colors",
            onclick: move |_| is_collapsed.set(!is_collapsed()),
            Icon { name: icon }
            if !is_collapsed() {
                span { "Collapse" }
            }
        }
    }
}
