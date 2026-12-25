use dioxus::prelude::*;

use crate::api::email_change::save_new_email;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::api::word_store::replace_word_owner;
use crate::route::Route;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::DOOR_LINK;
use crate::views::load_state::ShowSplashScreen;
use crate::views::ShowDoor;

#[component]
pub fn ShowNewEmail(token: String) -> Element {
    match (use_session().visit)() {
        Visit::Person(person) => rsx! { ShowNewEmailState { token, email: person.email } },
        Visit::Visitor => rsx! { ShowDoor {} },
        Visit::Loading | Visit::Failed(_) => rsx! { ShowSplashScreen {} },
    }
}

#[component]
fn ShowNewEmailState(token: String, email: String) -> Element {
    let session = use_session();
    let answer = use_resource(move || {
        let token = token.clone();
        async move {
            let person = save_new_email(token).await?;
            replace_word_owner(&person.email);
            session.open(person);
            Ok::<_, crate::api::client::ApiError>(())
        }
    });
    let (title, detail) = match &*answer.read() {
        None => return rsx! { ShowSplashScreen {} },
        Some(Ok(())) => (
            "Your new email works now",
            format!("You log in with {email}."),
        ),
        Some(Err(error)) => (
            "This link did not change your email",
            format!("{error} You log in with {email}."),
        ),
    };
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title,
            detail,
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: DOOR_LINK, "Open kilat" }
            },
        }
    }
}
