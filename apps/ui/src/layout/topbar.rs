use dioxus::prelude::*;

use crate::layout::nav::find_page_label;
use crate::layout::theme::use_theme;
use crate::route::Route;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;

#[component]
pub fn Topbar(is_drawer_open: Signal<bool>) -> Element {
    let route = use_route::<Route>();
    let page_label = find_page_label(&route);
    rsx! {
        header { class: "bg-background sticky top-0 z-20 flex h-14 items-center gap-3 border-b border-border px-4 sm:px-6",
            button {
                class: "grid size-9 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground lg:hidden",
                onclick: move |_| is_drawer_open.set(true),
                Icon { name: IconName::Menu, class: "size-5" }
            }
            div { class: "flex items-center gap-2 text-sm",
                span { class: "hidden text-muted-foreground sm:inline", "kilat" }
                Icon { name: IconName::ChevronRight, class: "hidden size-3.5 text-muted-foreground sm:block" }
                span { class: "font-medium text-foreground", "{page_label}" }
            }
            div { class: "flex-1" }
            SearchBox {}
            ThemeButton {}
            NotificationMenu {}
            div { class: "grid size-8 place-items-center rounded-full border border-border bg-muted text-[11px] font-medium text-foreground",
                "MS"
            }
        }
    }
}

#[component]
fn SearchBox() -> Element {
    rsx! {
        label { class: "hidden h-9 w-64 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm text-muted-foreground transition-colors focus-within:border-primary/50 md:flex",
            Icon { name: IconName::Search }
            input {
                class: "w-full bg-transparent text-foreground outline-none placeholder:text-muted-foreground",
                placeholder: "Search jobs, tenants...",
            }
            kbd { class: "rounded-md border border-border px-1.5 text-[10px]", "⌘K" }
        }
    }
}

#[component]
fn ThemeButton() -> Element {
    let theme = use_theme();
    let is_light = (theme.is_light)();
    let icon = if is_light {
        IconName::Moon
    } else {
        IconName::Sun
    };
    rsx! {
        button {
            class: "grid size-9 place-items-center rounded-md text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
            title: "Switch theme",
            onclick: move |_| theme.set_light(!is_light),
            Icon { name: icon, class: "size-[18px]" }
        }
    }
}

#[component]
fn NotificationMenu() -> Element {
    let mut is_open = use_signal(|| false);
    rsx! {
        div { class: "relative",
            button {
                class: "relative grid size-9 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground",
                onclick: move |_| is_open.set(!is_open()),
                Icon { name: IconName::Bell, class: "size-[18px]" }
                span { class: "absolute right-2 top-2 size-1.5 rounded-full bg-brand" }
            }
            if is_open() {
                NotificationPanel { is_open }
            }
        }
    }
}

#[component]
fn NotificationPanel(is_open: Signal<bool>) -> Element {
    rsx! {
        div { class: "bg-popover absolute right-0 top-11 z-30 w-80 rounded-lg border border-border p-2 animate-in fade-in zoom-in-95 duration-150",
            div { class: "flex items-center justify-between px-3 py-2",
                p { class: "text-sm font-semibold", "Notifications" }
                button {
                    class: "text-xs text-muted-foreground hover:text-foreground",
                    onclick: move |_| is_open.set(false),
                    "Close"
                }
            }
            NotificationRow { icon: IconName::CircleCheck, title: "Import finished", detail: "120 products saved", time: "2 min" }
            NotificationRow { icon: IconName::CircleAlert, title: "Job failed", detail: "market.example.id timed out", time: "12 min" }
            NotificationRow { icon: IconName::Zap, title: "Video ready", detail: "Kaos Polos, 8 s, 720p", time: "1 h" }
        }
    }
}

#[component]
fn NotificationRow(
    icon: IconName,
    title: &'static str,
    detail: &'static str,
    time: &'static str,
) -> Element {
    rsx! {
        div { class: "flex cursor-pointer gap-3 rounded-md p-3 transition-colors hover:bg-muted",
            div { class: "grid size-8 shrink-0 place-items-center text-muted-foreground",
                Icon { name: icon }
            }
            div { class: "min-w-0 flex-1",
                p { class: "text-sm font-medium text-foreground", "{title}" }
                p { class: "truncate text-xs text-muted-foreground", "{detail}" }
            }
            span { class: "text-[11px] text-muted-foreground", "{time}" }
        }
    }
}
