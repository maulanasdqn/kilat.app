use dioxus::prelude::*;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::NewPasswordRequest;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::validate_password;
use crate::views::account::attempt::ProblemBox;
use crate::views::account::fields::EmailField;
use crate::views::account::fields::PasswordField;
use crate::views::account::fields::PASSWORD_HINT;
use crate::views::account::frame::AccountFrame;
use crate::views::account::frame::SubmitButton;
use crate::views::account::frame::TEXT_LINK;

#[component]
pub fn ResetPassword() -> Element {
    let attempt = use_attempt();
    let email = use_signal(String::new);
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
        return rsx! { ResetSent { email, is_sent } };
    }
    rsx! {
        form { onsubmit: start,
            AccountFrame {
                title: "Set a new password",
                detail: "Write the email of your account. We send you a link.",
                actions: rsx! {
                    SubmitButton { label: "Send the link", is_running: attempt.is_running() }
                    Link { to: Route::LogIn {}, class: TEXT_LINK, "Back to log in" }
                },
                ProblemBox { attempt }
                EmailField { email }
            }
        }
    }
}

#[component]
fn ResetSent(email: Signal<String>, is_sent: Signal<bool>) -> Element {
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
        form { onsubmit: start,
            AccountFrame {
                title: "Look in your email",
                detail: "If {email} has an account, a link is on its way. It works for one hour.",
                actions: rsx! {
                    SubmitButton { label, is_running: attempt.is_running(), is_quiet: true }
                    button { r#type: "button", class: TEXT_LINK, onclick: move |_| is_sent.set(false), "Use another email" }
                },
                ProblemBox { attempt }
                div {
                    p { class: "font-semibold text-foreground", "No email after 2 minutes?" }
                    p { class: "mt-1 text-muted-foreground", "Look in spam, or check the address." }
                }
            }
        }
    }
}

#[component]
pub fn NewPassword(token: String) -> Element {
    let is_saved = use_signal(|| false);
    if !is_saved() {
        return rsx! { NewPasswordForm { token, is_saved } };
    }
    rsx! {
        AccountFrame {
            title: "Your new password works now",
            detail: "We ended the sessions on your other devices.",
            actions: rsx! { Link { to: Route::LogIn {}, class: TEXT_LINK, "Log in" } },
        }
    }
}

#[component]
fn NewPasswordForm(token: String, is_saved: Signal<bool>) -> Element {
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
        form { onsubmit: start,
            AccountFrame {
                title: "Write your new password",
                actions: rsx! {
                    SubmitButton { label: "Save the password", is_running: attempt.is_running() }
                    Link { to: Route::ResetPassword {}, class: TEXT_LINK, "Ask for a new link" }
                },
                ProblemBox { attempt }
                PasswordField { password, autocomplete: "new-password", hint: PASSWORD_HINT }
            }
        }
    }
}
