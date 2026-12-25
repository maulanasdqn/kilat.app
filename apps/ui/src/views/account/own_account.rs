use dioxus::prelude::*;

use crate::api::email_change::send_password_link;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::change_email::ShowChangeEmail;

const ROW: &str = "flex min-h-[4.25rem] items-center justify-between gap-4 border-b border-border";
const LINK: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4";

#[component]
pub fn ShowOwnAccount() -> Element {
    let Some(person) = use_session().person() else {
        return rsx! {};
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col",
            ShowBackLink { to: Route::Settings {}, label: "Settings" }
            h1 { tabindex: "-1", class: "mt-2 text-3xl font-bold tracking-tight text-foreground outline-none", "Your account" }
            section { class: "mt-6 border-y border-border py-4",
                ShowChangeEmail { email: person.email.clone() }
            }
            ShowPasswordRow { email: person.email }
            div { class: ROW,
                div { class: "flex min-w-0 flex-col py-3",
                    h2 { class: "text-[1.0625rem] font-semibold text-foreground", "Leave kilat" }
                    if person.features.has_plan {
                        p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "Your plan stops too" }
                    }
                }
                Link { to: Route::LeaveAccount {}, class: LINK, "Delete my account" }
            }
        }
    }
}

#[component]
fn ShowPasswordRow(email: String) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let start = move |_| {
        let email = email.clone();
        is_running.set(true);
        spawn(async move {
            match send_password_link(email.clone()).await {
                Ok(()) => toasts.show(
                    IconName::CircleCheck,
                    format!("We sent a link to {email}. It works for one hour"),
                ),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    rsx! {
        div { class: ROW,
            h2 { class: "text-[1.0625rem] font-semibold text-foreground", "Password" }
            button { r#type: "button", class: LINK, disabled: is_running(), onclick: start, "Set a new one" }
        }
    }
}
