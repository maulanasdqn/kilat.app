use dioxus::prelude::*;

use crate::api::session::use_session;
use crate::layout::nav::find_page_label;
use crate::layout::theme::use_theme;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowTopbar(is_drawer_open: Signal<bool>) -> Element {
    let route = use_route::<Route>();
    let page_label = find_page_label(&route);
    rsx! {
        header { class: "bg-background sticky top-0 z-20 flex h-14 items-center gap-3 border-b border-border px-4 sm:px-6",
            button {
                class: "grid size-9 place-items-center rounded-md text-muted-foreground hover:bg-muted hover:text-foreground lg:hidden",
                onclick: move |_| is_drawer_open.set(true),
                ShowIcon { name: IconName::Menu, class: "size-5" }
            }
            div { class: "flex items-center gap-2 text-sm",
                span { class: "hidden text-muted-foreground sm:inline", "kilat" }
                ShowIcon { name: IconName::ChevronRight, class: "hidden size-3.5 text-muted-foreground sm:block" }
                span { class: "font-medium text-foreground", "{page_label}" }
            }
            div { class: "flex-1" }
            ShowThemeButton {}
            ShowConnectionBadge {}
        }
    }
}

#[component]
fn ShowThemeButton() -> Element {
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
            ShowIcon { name: icon, class: "size-[18px]" }
        }
    }
}

#[component]
fn ShowConnectionBadge() -> Element {
    let session = use_session();
    let connection = session.current();
    let is_loaded = (session.connection)().is_some();
    let (dot, text) = match (is_loaded, connection.has_api_key()) {
        (false, _) => ("bg-warning", "Loading"),
        (true, true) => ("bg-success", "Own key"),
        (true, false) => ("bg-success", "Research tenant"),
    };
    rsx! {
        Link { to: Route::Settings {}, class: "inline-flex h-8 items-center gap-2 rounded-md border border-border px-3 text-xs text-muted-foreground hover:bg-muted hover:text-foreground",
            span { class: "size-2 rounded-full {dot}" }
            "{text}"
        }
    }
}
