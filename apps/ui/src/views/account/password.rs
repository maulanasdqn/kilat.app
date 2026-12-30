use dioxus::prelude::*;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::NewPasswordRequest;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowEmailField;
use crate::views::account::fields::ShowPasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::DOOR_LINK;

#[component]
pub fn ShowResetPassword() -> Element {
    let attempt = use_attempt();
    let email = use_session().typed.email;
    let mut is_sent = use_signal(|| false);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            send_quiet("/account/reset", &EmailRequest { email: email() }).await?;
            is_sent.set(true);
            Ok(())
        });
    };
    if is_sent() {
        return rsx! { ShowResetSent { email, is_sent } };
    }
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "Set a new password",
                detail: "Write the email of your account. We send you a link.",
                actions: rsx! {
                    ShowSubmitButton { label: "Send the link", is_running: attempt.is_running(), is_compact: true }
                    Link { to: Route::LogIn {}, class: DOOR_LINK, "Back to log in" }
                },
                ShowProblemBox { attempt }
                ShowEmailField { email }
            }
        }
    }
}

#[component]
fn ShowResetSent(email: Signal<String>, is_sent: Signal<bool>) -> Element {
    let attempt = use_attempt();
    let mut is_resent = use_signal(|| false);
    let start = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(async move {
            send_quiet("/account/reset", &EmailRequest { email: email() }).await?;
            is_resent.set(true);
            Ok(())
        });
    };
    let label = if is_resent() {
        "Sent again"
    } else {
        "Send it again"
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "Look in your email",
                detail: "If {email} has an account, a link is on its way. It works for one hour.",
                actions: rsx! {
                    ShowSubmitButton { label, is_running: attempt.is_running(), is_compact: true, is_quiet: true }
                    button { r#type: "button", class: DOOR_LINK, onclick: move |_| is_sent.set(false), "Use another email" }
                },
                ShowProblemBox { attempt }
                div {
                    p { class: "font-semibold text-foreground", "No email after 2 minutes?" }
                    p { class: "mt-1 text-muted-foreground", "Look in spam, or check the address." }
                }
            }
        }
    }
}

#[component]
pub fn ShowNewPassword(token: String) -> Element {
    let is_saved = use_signal(|| false);
    if !is_saved() {
        return rsx! { ShowNewPasswordForm { token, is_saved } };
    }
    rsx! {
        ShowAccountFrame {
            has_panel: true,
            title: "Your new password works now",
            detail: "We ended the sessions on your other devices.",
            actions: rsx! { Link { to: Route::LogIn {}, class: DOOR_LINK, "Log in" } },
        }
    }
}

#[component]
fn ShowNewPasswordForm(token: String, is_saved: Signal<bool>) -> Element {
    let session = use_session();
    let attempt = use_attempt();
    let password = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let token = token.clone();
        attempt.start(async move {
            let password = password();
            validate_password(&password)?;
            send_quiet("/account/password", &NewPasswordRequest { token, password }).await?;
            session.refresh().await;
            is_saved.set(true);
            Ok(())
        });
    };
    rsx! {
        form { method: "post", onsubmit: start,
            ShowAccountFrame {
                has_panel: true,
                title: "Write your new password",
                actions: rsx! {
                    ShowSubmitButton { label: "Save the password", is_running: attempt.is_running(), is_compact: true }
                    Link { to: Route::ResetPassword {}, class: DOOR_LINK, "Ask for a new link" }
                },
                ShowProblemBox { attempt }
                ShowPasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
            }
        }
    }
}
