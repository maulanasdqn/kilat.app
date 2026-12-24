use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ProblemBox;
use crate::views::account::fields::EmailField;
use crate::views::account::fields::PasswordField;
use crate::views::account::frame::AccountFrame;
use crate::views::account::frame::SubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::account::sign_up::SignedInNote;

#[component]
pub fn LogIn() -> Element {
    let navigator = use_navigator();
    if matches!((use_session().visit)(), Visit::Person(_)) {
        return rsx! { SignedInNote {} };
    }
    rsx! {
        LogInForm { title: "Welcome back", on_done: move |()| { navigator.replace(Route::Dashboard {}); } }
    }
}

#[component]
pub fn LogInForm(title: String, on_done: EventHandler<()>) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let email = use_signal(String::new);
    let password = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let body = Credentials {
                email: email(),
                password: password(),
            };
            let person = send_json::<_, Person>("/account/session", &body).await?;
            on_done.call(());
            session.open(person);
            Ok(())
        });
    };
    rsx! {
        form { onsubmit: start,
            AccountFrame {
                title,
                actions: rsx! {
                    SubmitButton { label: "Log in", is_running: attempt.is_running() }
                    Link { to: Route::SignUp {}, class: TEXT_LINK, "Create an account" }
                },
                ProblemBox { attempt }
                EmailField { email }
                PasswordField { password, autocomplete: "current-password" }
                Link { to: Route::ResetPassword {}, class: "font-semibold text-foreground hover:underline", "Set a new password" }
            }
        }
    }
}
