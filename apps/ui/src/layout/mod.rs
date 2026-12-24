mod account_menu;
mod nav;
mod page_visits;
mod sidebar;
mod team;
mod theme;

use dioxus::prelude::*;

pub use account_menu::ShowAccountButton;
pub use page_visits::ShowBackLink;
pub use team::ShowTeamLayout;

use crate::api::session::install_session;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::layout::nav::find_page_label;
use crate::layout::page_visits::use_page_visits;
use crate::layout::sidebar::ShowBottomBar;
use crate::layout::sidebar::ShowSidebar;
use crate::layout::theme::install_theme;
use crate::route::Route;
use crate::ui::toast::install_toasts;
use crate::ui::toast::ShowToastStack;
use crate::views::install_market;
use crate::views::install_save_target;
use crate::views::install_saved_items;
use crate::views::load_saved_items;
use crate::views::ShowErrorCard;
use crate::views::ShowSaveSheet;
use crate::views::ShowSignUp;
use crate::views::ShowSplashScreen;

#[component]
pub fn ShowRootLayout() -> Element {
    let theme = install_theme();
    install_toasts();
    install_saved_items();
    install_save_target();
    let session = install_session();
    let is_shared = matches!(use_route::<Route>(), Route::SharedBoard { .. });
    let is_ready = (session.visit)() != Visit::Loading;
    let theme_class = if (theme.is_light)() { "light" } else { "dark" };
    rsx! {
        if is_shared {
            document::Meta { name: "robots", content: "noindex, nofollow" }
            document::Meta { name: "referrer", content: "no-referrer" }
        }
        div { class: "{theme_class} app-backdrop min-h-dvh text-foreground",
            if is_ready {
                Outlet::<Route> {}
            } else {
                ShowSplashScreen {}
            }
            ShowToastStack {}
        }
    }
}

#[component]
pub fn ShowAppLayout() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { ShowSplashScreen {} },
        Visit::Visitor => rsx! { ShowSignUp {} },
        Visit::Failed(error) => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        Visit::Person(_) => rsx! { ShowAppShell {} },
    }
}

#[component]
fn ShowAppShell() -> Element {
    let route = use_route::<Route>();
    let title = format!("{} | kilat", find_page_label(&route));
    let address = route.to_string();
    let path = address.split('?').next().unwrap_or_default().to_string();
    use_page_visits(&path);
    load_saved_items();
    install_market();
    rsx! {
        document::Title { "{title}" }
        div { class: "flex h-dvh overflow-hidden",
            ShowSaveSheet {}
            ShowSidebar {}
            div { class: "flex min-w-0 flex-1 flex-col",
                main { class: "flex-1 overflow-y-auto",
                    div { class: "mx-auto max-w-7xl p-4 sm:p-6 lg:p-8",
                        div { key: "{path}", class: "motion-page space-y-6",
                            Outlet::<Route> {}
                        }
                    }
                }
                ShowBottomBar {}
            }
        }
    }
}
