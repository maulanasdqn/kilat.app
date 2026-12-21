use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub fn AppLayout() -> Element {
    rsx! {
        div { class: "flex h-screen bg-background",
            Sidebar {}
            main { class: "flex-1 overflow-y-auto p-6",
                Outlet::<Route> {}
            }
        }
    }
}

#[component]
fn Sidebar() -> Element {
    rsx! {
        nav { class: "w-64 border-r border-border flex flex-col bg-card",
            div { class: "p-6 border-b border-border",
                h1 { class: "text-xl font-bold text-foreground",
                    "kilat.app"
                }
                p { class: "text-xs text-muted-foreground mt-1",
                    "Web Scraping Platform"
                }
            }
            div { class: "flex-1 p-3 space-y-1",
                NavItem { to: Route::Dashboard {}, label: "Dashboard" }
                NavItem { to: Route::Playground {}, label: "Playground" }
                NavItem { to: Route::Jobs {}, label: "Jobs" }
                NavItem { to: Route::Tenants {}, label: "Tenants" }
                NavItem { to: Route::Carriers {}, label: "Carriers" }
                NavItem { to: Route::Metrics {}, label: "Metrics" }
                NavItem { to: Route::Settings {}, label: "Settings" }
            }
        }
    }
}

#[component]
fn NavItem(to: Route, label: &'static str) -> Element {
    let base = "flex items-center gap-3 px-3 py-2 rounded-lg text-sm";
    let style = "text-muted-foreground hover:text-foreground hover:bg-secondary/50";
    let class = format!("{base} {style} transition-colors");
    rsx! {
        Link { to, class, "{label}" }
    }
}
