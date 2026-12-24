use dioxus::prelude::*;

use crate::api::account_types::LinkRequest;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::frame::AccountFrame;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::log_in::LogInForm;
use crate::views::load_state::SplashScreen;

#[component]
pub fn ConfirmEmail(token: String) -> Element {
    match (use_session().visit)() {
        Visit::Person(_) => rsx! { ConfirmState { token } },
        Visit::Visitor => rsx! {
            LogInForm { title: "Log in to confirm your email", on_done: move |()| {} }
        },
        Visit::Loading | Visit::Failed(_) => rsx! { SplashScreen {} },
    }
}

#[component]
fn ConfirmState(token: String) -> Element {
    let session = use_session();
    let answer = use_resource(move || {
        let body = LinkRequest {
            token: token.clone(),
        };
        async move { send_quiet("/account/confirmation", &body).await }
    });
    use_effect(move || {
        if matches!(&*answer.read(), Some(Ok(()))) {
            spawn(session.refresh());
        }
    });
    let is_confirmed = session.person().is_some_and(|person| person.is_confirmed);
    let (title, detail) = match &*answer.read() {
        None => return rsx! { SplashScreen {} },
        Some(Err(error)) if !is_confirmed => ("We could not confirm your email", error.to_string()),
        Some(_) => (
            "Your email is confirmed",
            "Now you can follow shops.".to_string(),
        ),
    };
    rsx! {
        AccountFrame {
            title,
            detail,
            actions: rsx! { Link { to: Route::Dashboard {}, class: TEXT_LINK, "Open kilat" } },
        }
    }
}
