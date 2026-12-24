use dioxus::prelude::*;
use serde_json::json;

use crate::api::account_types::EmailRequest;
use crate::api::account_types::Person;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::layout::list_nav_entries;
use crate::layout::use_theme;
use crate::layout::NavSection;
use crate::ui::button::Button;
use crate::ui::button::ButtonVariant;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::switch::Switch;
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
    let session = use_session();
    let person = session.person();
    rsx! {
        PageHeader { title: "Account" }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            if let Some(person) = person {
                AccountCard { person }
            }
            PreferenceCard {}
            if session.is_team() {
                TeamCard {}
            }
        }
    }
}

#[component]
fn AccountCard(person: Person) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let email = person.email.clone();
    let close_session = move |_| {
        spawn(async move {
            if let Err(error) = session.close().await {
                toasts.show(IconName::CircleAlert, error.to_string());
            }
        });
    };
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
                    Button { variant: ButtonVariant::Outline, onclick: close_session, "Log out" }
                }
            }
        }
    }
}

#[component]
fn PreferenceCard() -> Element {
    let theme = use_theme();
    rsx! {
        Card {
            CardHeader { SectionTitle { icon: IconName::Sliders, title: "Preferences" } }
            CardContent {
                div { class: "flex items-center gap-3 py-2",
                    Icon { name: IconName::Sun, class: "text-muted-foreground" }
                    p { class: "flex-1 text-sm font-medium text-foreground", "Light theme" }
                    Switch { is_on: (theme.is_light)(), on_toggle: move |is_on| theme.set_light(is_on) }
                }
            }
        }
    }
}

#[component]
fn TeamCard() -> Element {
    let pages = list_nav_entries()
        .into_iter()
        .filter(|entry| entry.section == NavSection::Team);
    rsx! {
        Card { class: "lg:hidden",
            CardHeader { SectionTitle { icon: IconName::ListChecks, title: "For our team" } }
            CardContent { class: "divide-y divide-border",
                for entry in pages {
                    Link { key: "{entry.label}", to: entry.route, class: "flex h-12 items-center text-base text-foreground", "{entry.label}" }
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
