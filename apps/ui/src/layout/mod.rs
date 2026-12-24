mod account_menu;
mod nav;
mod page_visits;
mod sidebar;
mod team;
mod theme;

use dioxus::prelude::*;

pub use account_menu::AccountButton;
pub use page_visits::BackLink;
pub use team::TeamLayout;

use crate::api::session::install_session;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::layout::nav::find_page_label;
use crate::layout::page_visits::use_page_visits;
use crate::layout::sidebar::BottomBar;
use crate::layout::sidebar::Sidebar;
use crate::layout::theme::install_theme;
use crate::route::Route;
use crate::ui::toast::install_toasts;
use crate::ui::toast::ToastStack;
use crate::views::install_market;
use crate::views::install_save_target;
use crate::views::ErrorCard;
use crate::views::SaveSheet;
use crate::views::SignUp;
use crate::views::SplashScreen;

#[component]
pub fn RootLayout() -> Element {
    let theme = install_theme();
    install_toasts();
    let session = install_session();
    let is_ready = (session.visit)() != Visit::Loading;
    let theme_class = if (theme.is_light)() { "light" } else { "dark" };
    rsx! {
        div { class: "{theme_class} app-backdrop min-h-dvh text-foreground",
            if is_ready {
                Outlet::<Route> {}
            } else {
                SplashScreen {}
            }
            ToastStack {}
        }
    }
}

#[component]
pub fn AppLayout() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { SplashScreen {} },
        Visit::Visitor => rsx! { SignUp {} },
        Visit::Failed(error) => rsx! { div { class: "mx-auto max-w-xl p-6", ErrorCard { error } } },
        Visit::Person(_) => rsx! { AppShell {} },
    }
}

#[component]
fn AppShell() -> Element {
    let route = use_route::<Route>();
    let title = format!("{} | kilat", find_page_label(&route));
    let address = route.to_string();
    let path = address.split('?').next().unwrap_or_default().to_string();
    use_page_visits(&path);
    install_save_target();
    install_market();
    rsx! {
        document::Title { "{title}" }
        div { class: "flex h-dvh overflow-hidden",
            SaveSheet {}
            Sidebar {}
            div { class: "flex min-w-0 flex-1 flex-col",
                main { class: "flex-1 overflow-y-auto",
                    div { class: "mx-auto max-w-7xl p-4 sm:p-6 lg:p-8",
                        div { key: "{path}", class: "motion-page space-y-6",
                            Outlet::<Route> {}
                        }
                    }
                }
                BottomBar {}
            }
        }
    }
}
