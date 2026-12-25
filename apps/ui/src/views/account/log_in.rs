use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::session::use_session;
use crate::api::session::TypedLogin;
use crate::api::session::Visit;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::DOOR_LINK;
use crate::views::account::left::open_left_page;
use crate::views::account::sign_up::ShowSignedInNote;

const HOME_DETAIL: &str = "Your boards and the shops you follow are where you left them.";

#[component]
pub fn ShowLogIn() -> Element {
    let navigator = use_navigator();
    if matches!((use_session().visit)(), Visit::Person(_)) {
        return rsx! { ShowSignedInNote {} };
    }
    rsx! {
        ShowLogInForm { title: "Welcome back", on_done: move |()| { navigator.replace(Route::Dashboard {}); } }
    }
}

async fn open_account(email: String, password: String) -> Result<Person, ApiError> {
    let body = Credentials { email, password };
    send_json("/account/session", &body).await
}

#[component]
pub fn ShowLogInForm(
    title: String,
    #[props(default = HOME_DETAIL)] detail: &'static str,
    on_done: EventHandler<()>,
) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let TypedLogin { email, password } = session.typed;
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            let person = open_account(email(), password()).await?;
            if !open_left_page(&person) {
                on_done.call(());
                session.open(person);
            }
            Ok(())
        });
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title,
                detail,
                actions: rsx! {
                    ShowSubmitButton { label: "Log in", is_running: attempt.is_running(), is_round: true }
                    Link { to: Route::SignUp { shop: String::new() }, class: DOOR_LINK, "No account yet? Create one" }
                },
                ShowProblemBox { attempt }
                ShowEmailField { email }
                ShowPasswordField {
                    password,
                    autocomplete: "current-password",
                    label_end: rsx! { ShowResetLink {} },
                }
            }
        }
    }
}

#[component]
fn ShowResetLink() -> Element {
    rsx! {
        Link { to: Route::ResetPassword {}, class: "-my-3 inline-flex min-h-11 items-center text-[0.9375rem] text-muted-foreground hover:text-foreground hover:underline", "Set a new password" }
    }
}
