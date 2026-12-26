mod account_menu;
mod connection_band;
mod nav;
mod page_visits;
mod sidebar;
mod team;
mod theme;
pub mod theme_button;

use dioxus::prelude::*;

pub use account_menu::ShowAccountButton;
pub use page_visits::ShowBackLink;
pub use team::ShowTeamLayout;

use crate::api::account_types::PlanEnd;
use crate::api::client::fetch_text;
use crate::api::early::install_early_answers;
use crate::api::session::install_session;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::word_store::wait_for_new_brand;
use crate::browser::open_address;
use crate::browser::send_early_words;
use crate::browser::wait_for_return;
use crate::clock::install_clock;
use crate::clock::load_clock;
use crate::layout::connection_band::install_connection_watch;
use crate::layout::connection_band::ShowConnectionBand;
use crate::layout::nav::find_page_label;
use crate::layout::page_visits::use_page_visits;
use crate::layout::sidebar::ShowBottomBar;
use crate::layout::sidebar::ShowSidebar;
use crate::layout::theme::install_theme;
use crate::route::Route;
use crate::ui::sheet::install_sheet_watch;
use crate::ui::toast::install_toasts;
use crate::ui::toast::ShowToastStack;
use crate::views::install_market;
use crate::views::install_save_target;
use crate::views::install_saved_items;
use crate::views::load_saved_items;
use crate::views::ShowDoor;
use crate::views::ShowErrorCard;
use crate::views::ShowLogInAgain;
use crate::views::ShowSaveSheet;
use crate::views::ShowSplashScreen;

fn has_app_shell(route: &Route) -> bool {
    !matches!(
        route,
        Route::SignUp { .. }
            | Route::LogIn {}
            | Route::ResetPassword {}
            | Route::NewPassword { .. }
            | Route::ConfirmEmail { .. }
            | Route::NewEmail { .. }
            | Route::Join { .. }
            | Route::LeaveAccount {}
            | Route::LeftAccount {}
            | Route::StopEmails { .. }
            | Route::YesLink { .. }
            | Route::SharedBoard { .. }
            | Route::Moved {}
            | Route::Welcome {}
            | Route::NotFound { .. }
    )
}

fn has_server_page(route: &Route) -> bool {
    !matches!(
        route,
        Route::ConfirmEmail { .. }
            | Route::NewEmail { .. }
            | Route::Join { .. }
            | Route::LeaveAccount {}
            | Route::LeftAccount {}
            | Route::ConnectedBlog { .. }
            | Route::StopEmails { .. }
            | Route::YesLink { .. }
            | Route::OpenBrand { .. }
            | Route::Moved {}
            | Route::Welcome {}
    )
}

#[component]
pub fn ShowRootLayout() -> Element {
    let theme = install_theme();
    install_toasts();
    install_sheet_watch();
    install_saved_items();
    install_save_target();
    install_early_answers();
    install_clock();
    let session = install_session();
    install_connection_watch();
    let route = use_route::<Route>();
    let is_shared = matches!(route, Route::SharedBoard { .. } | Route::YesLink { .. });
    let has_band = has_app_shell(&route) && session.person().is_some();
    let mut is_started = use_signal(|| false);
    use_effect(move || {
        send_early_words();
        is_started.set(true);
    });
    let can_show = is_started() || has_server_page(&route);
    let is_ready = can_show && (is_shared || (session.visit)() != Visit::Loading);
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
            if !has_band {
                div { class: "fixed inset-x-0 bottom-0 z-40", ShowConnectionBand {} }
            }
            ShowLogInAgain {}
            ShowToastStack {}
        }
    }
}

#[component]
pub fn ShowAppLayout() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { ShowSplashScreen {} },
        Visit::Visitor => rsx! { ShowDoor {} },
        Visit::Failed(error) => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        Visit::Person(_) => rsx! { ShowAppShell {} },
    }
}

fn open_first_page(route: &Route) {
    let pages = navigator();
    let session = use_session();
    let is_start = matches!(route, Route::Dashboard {} | Route::Create {});
    let first = if session.has_new_move() {
        Some(Route::Moved {})
    } else if session.find_plan_end() == Some(PlanEnd::New) {
        Some(Route::TrialEnd {})
    } else {
        None
    };
    let first = first.filter(|_| is_start);
    use_effect(use_reactive!(|first| {
        if let Some(page) = first {
            pages.replace(page);
        }
    }));
}

fn use_shell_work() {
    use_future(|| async {
        load_clock().await;
    });
    use_future(|| async {
        if wait_for_new_brand().await {
            open_address("/");
        }
    });
    use_future(|| async {
        loop {
            wait_for_return().await;
            let _ = fetch_text("/account").await;
        }
    });
}

#[component]
fn ShowAppShell() -> Element {
    let route = use_route::<Route>();
    let title = format!("{} | kilat", find_page_label(&route));
    let address = route.to_string();
    let path = address.split('?').next().unwrap_or_default().to_string();
    use_page_visits(&path);
    open_first_page(&route);
    load_saved_items();
    install_market();
    use_shell_work();
    rsx! {
        document::Title { "{title}" }
        div { class: "flex h-dvh overflow-hidden",
            ShowSaveSheet {}
            ShowSidebar {}
            div { class: "flex min-w-0 flex-1 flex-col",
                main { class: "flex-1 overflow-y-auto",
                    div { class: "mx-auto max-w-7xl p-4 sm:p-6 lg:p-8",
                        crate::views::ShowWaitNote {}
                        div { key: "{path}", class: "motion-page space-y-6",
                            Outlet::<Route> {}
                        }
                    }
                }
                ShowConnectionBand {}
                ShowBottomBar {}
            }
        }
    }
}
