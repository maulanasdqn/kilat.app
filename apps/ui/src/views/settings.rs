use dioxus::prelude::*;
use serde_json::json;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::Person;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;

async fn send_confirm_link(toasts: Toasts) {
    match send_quiet("/account/confirmation/email", &json!({})).await {
        Ok(()) => toasts.show(IconName::CircleCheck, "The link is on its way."),
        Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
    }
}

async fn send_password_link(email: String, toasts: Toasts) {
    match send_quiet("/account/reset", &EmailRequest { email }).await {
        Ok(()) => toasts.show(IconName::CircleCheck, "The link is on its way."),
        Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
    }
}

#[component]
pub fn Settings() -> Element {
    let person = use_session().person();
    rsx! {
        PageHeader { title: "Settings" }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            if let Some(person) = person {
                AccountCard { person }
            }
            BrandCard {}
        }
    }
}

#[component]
fn BrandCard() -> Element {
    rsx! {
        Card {
            CardHeader { SectionTitle { icon: IconName::Store, title: "Your brand" } }
            CardContent { class: "space-y-4",
                p { class: "text-sm text-muted-foreground", "We use it to pick the ads that you see first" }
                Link { to: Route::Welcome {}, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Open my brand" }
            }
        }
    }
}

#[component]
fn AccountCard(person: Person) -> Element {
    let toasts = use_toasts();
    let email = person.email.clone();
    rsx! {
        Card {
            CardHeader { SectionTitle { icon: IconName::Users, title: "Account" } }
            CardContent { class: "space-y-4",
                p { class: "break-all text-sm font-medium text-foreground", "{person.email}" }
                if !person.is_confirmed {
                    p { class: "text-sm text-muted-foreground", "Confirm your email to follow shops. Open the link that we sent to you." }
                }
                div { class: "flex flex-wrap gap-2",
                    if !person.is_confirmed {
                        Button { onclick: move |_| { spawn(send_confirm_link(toasts)); }, "Send the link again" }
                    }
                    Button { variant: ButtonVariant::Outline, onclick: move |_| { spawn(send_password_link(email.clone(), toasts)); }, "Set a new password" }
                }
            }
        }
    }
}

#[component]
fn SectionTitle(icon: IconName, title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            div { class: "text-muted-foreground", Icon { name: icon } }
            h3 { class: "font-semibold", "{title}" }
        }
    }
}
