use dioxus::prelude::*;

use crate::api::account_types::Credentials;
use crate::api::account_types::Person;
use crate::api::client::send_json;
use crate::api::connection::has_login_ended;
use crate::api::connection::restore_login;
use crate::api::session::use_session;
use crate::browser::open_address;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::frame::ShowSubmitButton;

const LINK: &str =
    "min-h-11 cursor-pointer text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowLogInAgain() -> Element {
    let person = use_session().person();
    match person {
        Some(person) if has_login_ended() => rsx! { ShowLogInSheet { email: person.email } },
        _ => rsx! {},
    }
}

#[component]
fn ShowLogInSheet(email: String) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let password = use_signal(String::new);
    let wanted = email.clone();
    let start = move |event: FormEvent| {
        event.prevent_default();
        let body = Credentials {
            email: wanted.clone(),
            password: password(),
        };
        attempt.start(async move {
            let person = send_json::<_, Person>("/account/session", &body).await?;
            session.open(person);
            restore_login();
            Ok(())
        });
    };
    rsx! {
        div { class: "fixed inset-0 z-[60] m-0 flex items-end justify-center bg-black/60 sm:items-center",
            form { class: "flex max-h-dvh w-full flex-col gap-5 overflow-y-auto rounded-t-2xl bg-card px-5 pb-8 pt-7 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "Log in again", aria_modal: true, onsubmit: start,
                div { class: "space-y-2",
                    h2 { class: "text-2xl font-bold tracking-tight text-foreground", "Log in again" }
                    p { class: "text-base leading-6 text-foreground/80", "You were away for a while. After this, you are back on this page, and your words are still here" }
                }
                ShowProblemBox { attempt }
                div {
                    p { class: "text-[15px] leading-6 text-muted-foreground", "Email" }
                    p { class: "break-words text-base font-semibold text-foreground", "{email}" }
                }
                ShowPasswordField { password, autocomplete: "current-password" }
                ShowSubmitButton { label: "Log in", is_running: attempt.is_running() }
                div { class: "flex items-center justify-between gap-4",
                    button { r#type: "button", class: LINK, onclick: move |_| open_address("/reset-password"), "Set a new password" }
                    button { r#type: "button", class: LINK, onclick: move |_| open_address("/log-in"), "Not you?" }
                }
            }
        }
    }
}
