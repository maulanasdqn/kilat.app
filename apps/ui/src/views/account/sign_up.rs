use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::log_in::ShowLogInForm;

#[component]
pub fn ShowDoor() -> Element {
    let mut has_account = use_session().has_old_login;
    if has_account() {
        return rsx! { ShowLogInForm { title: "Welcome back", on_done: |()| {} } };
    }
    rsx! { ShowSignUpForm { on_log_in: move |()| has_account.set(true) } }
}

#[component]
pub fn ShowSignUp() -> Element {
    rsx! { ShowSignUpForm {} }
}

#[component]
fn ShowSignUpForm(#[props(default)] on_log_in: Option<EventHandler<()>>) -> Element {
    let session = use_session();
    let navigator = use_navigator();
    let attempt = use_attempt();
    let email = use_signal(String::new);
    let password = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            validate_password(&password())?;
            let body = Credentials {
                email: email(),
                password: password(),
            };
            let person = send_json::<_, Person>("/account", &body).await?;
            navigator.replace(Route::Welcome {});
            session.open(person);
            Ok(())
        });
    };
    if matches!((session.visit)(), Visit::Person(_)) && !attempt.is_running() {
        return rsx! { ShowSignedInNote {} };
    }
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "See the ads that run in your market",
                detail: "Save the good ones and follow the shops you want to beat.",
                actions: rsx! {
                    ShowSubmitButton { label: "Create account", is_running: attempt.is_running() }
                    ShowLogInLink { on_log_in }
                },
                ShowProblemBox { attempt }
                ShowEmailField { email }
                ShowPasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
            }
        }
    }
}

#[component]
fn ShowLogInLink(on_log_in: Option<EventHandler<()>>) -> Element {
    let label = "I already have an account";
    if let Some(on_log_in) = on_log_in {
        return rsx! {
            button { r#type: "button", class: TEXT_LINK, onclick: move |_| on_log_in.call(()), "{label}" }
        };
    }
    rsx! { Link { to: Route::LogIn {}, class: TEXT_LINK, "{label}" } }
}

#[component]
pub fn ShowSignedInNote() -> Element {
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "You are logged in",
            actions: rsx! { Link { to: Route::Dashboard {}, class: TEXT_LINK, "Open kilat" } },
        }
    }
}
