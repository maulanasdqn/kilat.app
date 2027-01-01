mod account_menu;
mod app_state;
mod connection_band;
mod nav;
mod nav_active;
mod page_visits;
mod sidebar;
mod team;
mod theme;
pub mod theme_button;
mod theme_store;

use dioxus::prelude::*;

pub use account_menu::ShowAccountButton;
pub use page_visits::{use_last_page, ShowBackLink};
pub use team::ShowTeamLayout;

use crate::api::account_types::PlanEnd;
use crate::api::client::fetch_text;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::word_store::wait_for_new_brand;
use crate::browser::open_address;
use crate::browser::send_early_words;
use crate::browser::wait_for_return;
use crate::clock::load_clock;
use crate::layout::app_state::install_app_state;
use crate::layout::connection_band::ShowConnectionBand;
use crate::layout::nav::find_page_label;
use crate::layout::page_visits::use_page_visits;
use crate::layout::sidebar::ShowBottomBar;
use crate::layout::sidebar::ShowSidebar;
use crate::parts::load_later_parts;
use crate::parts::send_part_facts;
use crate::parts::Part;
use crate::route::Route;
use crate::ui::toast::ShowToastStack;
use crate::views::install_market;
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
            | Route::ConnectedDiscord { .. }
            | Route::StopEmails { .. }
            | Route::YesLink { .. }
            | Route::OpenBrand { .. }
            | Route::Moved {}
            | Route::Welcome {}
    )
}

fn find_early_part(route: &Route) -> Option<Part> {
    match route {
        Route::YesLink { .. } => Some(Part::Yes),
        Route::Welcome {} => Some(Part::Home),
        Route::LeaveAccount {} | Route::ConnectedBlog { .. } | Route::OpenBrand { .. } => {
            Some(Part::Settings)
        }
        _ => None,
    }
}

#[component]
pub fn ShowRootLayout() -> Element {
    let (theme, session) = install_app_state();
    let route = use_route::<Route>();
    let is_shared = matches!(route, Route::SharedBoard { .. } | Route::YesLink { .. });
    let has_band = has_app_shell(&route) && session.person().is_some();
    use_hook(|| find_early_part(&route).map(send_part_facts));
    let mut is_started = use_signal(|| false);
    use_effect(move || {
        send_early_words();
        is_started.set(true);
    });
    let can_show = is_started() || has_server_page(&route);
    let is_ready = can_show && (is_shared || (session.visit)() != Visit::Loading);
    let theme_class = theme.find_class();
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
    use_future(load_later_parts);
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
                main { class: "relative flex-1 overflow-y-auto",
                    div { class: "mx-auto max-w-[100rem] p-4 sm:p-6 lg:p-8",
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
