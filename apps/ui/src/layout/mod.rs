mod nav;
mod sidebar;
mod theme;
mod topbar;

use dioxus::prelude::*;

pub use theme::use_theme;

use crate::api::session::install_session;
use crate::layout::sidebar::Sidebar;
use crate::layout::theme::install_theme;
use crate::layout::topbar::Topbar;
use crate::route::Route;
use crate::ui::toast::install_toasts;
use crate::ui::toast::ToastStack;

#[component]
pub fn AppLayout() -> Element {
    let theme = install_theme();
    install_toasts();
    install_session();
    let is_collapsed = use_signal(|| false);
    let mut is_drawer_open = use_signal(|| false);
    let route = use_route::<Route>();
    let theme_class = if (theme.is_light)() { "light" } else { "dark" };
    rsx! {
        div { class: "{theme_class} app-backdrop flex h-screen overflow-hidden text-foreground",
            if is_drawer_open() {
                div {
                    class: "fixed inset-0 z-30 bg-black/50 lg:hidden animate-in fade-in",
                    onclick: move |_| is_drawer_open.set(false),
                }
            }
            Sidebar { is_collapsed, is_drawer_open }
            div { class: "flex min-w-0 flex-1 flex-col",
                Topbar { is_drawer_open }
                main { class: "flex-1 overflow-y-auto",
                    div { class: "mx-auto max-w-7xl p-4 sm:p-6 lg:p-8",
                        div { key: "{route}", class: "motion-page space-y-6",
                            Outlet::<Route> {}
                        }
                    }
                }
            }
            ToastStack {}
        }
    }
}
