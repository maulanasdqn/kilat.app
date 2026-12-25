use dioxus::prelude::*;

use crate::api::account_types::LinkRequest;
use crate::api::client::send_json;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::shop_types::WishResult;
use crate::route::Route;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::DOOR_LINK;
use crate::views::account::log_in::ShowLogInForm;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowSplashScreen;
use crate::views::shop_words::format_wishes;
use crate::views::shop_words::has_wishes;

#[component]
pub fn ShowConfirmEmail(token: String) -> Element {
    match (use_session().visit)() {
        Visit::Person(_) => rsx! { ShowConfirmState { token } },
        Visit::Visitor => rsx! {
            ShowLogInForm { title: "Log in to confirm your email", on_done: move |()| {} }
        },
        Visit::Loading | Visit::Failed(_) => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowConfirmState(token: String) -> Element {
    let session = use_session();
    let answer = use_resource(move || {
        let body = LinkRequest {
            token: token.clone(),
        };
        async move { send_json::<_, WishResult>("/account/confirmation", &body).await }
    });
    use_effect(move || {
        if matches!(&*answer.read(), Some(Ok(_))) {
            spawn(session.refresh());
        }
    });
    let is_confirmed = session.person().is_some_and(|person| person.is_confirmed);
    let (title, detail) = match &*answer.read() {
        None => return rsx! { ShowSplashScreen {} },
        Some(Err(error)) if !is_confirmed => ("We could not confirm your email", error.to_string()),
        Some(Ok(result)) => ("Your email is confirmed", format_wishes(result)),
        Some(Err(_)) => ("Your email is confirmed", String::new()),
    };
    let has_shops = matches!(&*answer.read(), Some(Ok(result)) if has_wishes(result));
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title,
            detail,
            actions: rsx! {
                if has_shops {
                    Link { to: Route::Brands { list: ListQuery::default() }, class: DOOR_LINK, "See who you follow" }
                }
                Link { to: Route::Dashboard {}, class: DOOR_LINK, "Open kilat" }
            },
        }
    }
}
