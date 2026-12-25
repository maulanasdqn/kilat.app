use dioxus::prelude::*;

use crate::api::account_calls::send_confirm_link;
use crate::api::account_types::EmailRequest;
use crate::api::account_types::Person;
use crate::api::client::send_quiet;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::blog::ShowBlogCard;
use crate::views::mail_card::ShowMailCard;
use crate::views::own_brands::ShowBrandAction;
use crate::views::publish::ShowZoneCard;

async fn send_link_again(toasts: Toasts) {
    match send_confirm_link().await {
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
pub fn ShowSettings() -> Element {
    let person = use_session().person();
    let can_write = use_session().can_write();
    let has_person = person.is_some();
    rsx! {
        ShowPageHeader { title: "Settings" }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            if let Some(person) = person {
                ShowAccountCard { person }
            }
            ShowBrandCard {}
            if can_write {
                ShowZoneCard {}
                ShowBlogCard {}
            }
            if has_person {
                ShowMailCard {}
            }
        }
    }
}

#[component]
fn ShowBrandCard() -> Element {
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Store, title: "Your brand" } }
            ShowCardContent { class: "space-y-4",
                p { class: "text-sm text-muted-foreground", "We use it to pick the ads that you see first" }
                Link { to: Route::Welcome {}, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Open my brand" }
                div { ShowBrandAction {} }
            }
        }
    }
}

#[component]
fn ShowAccountCard(person: Person) -> Element {
    let toasts = use_toasts();
    let email = person.email.clone();
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Users, title: "Account" } }
            ShowCardContent { class: "space-y-4",
                p { class: "break-all text-sm font-medium text-foreground", "{person.email}" }
                if !person.is_confirmed {
                    p { class: "text-sm text-muted-foreground", "Confirm your email to share a board, or to follow a shop that kilat does not know yet. Open the link that we sent to you." }
                }
                div { class: "flex flex-wrap gap-2",
                    if !person.is_confirmed {
                        ShowButton { onclick: move |_| { spawn(send_link_again(toasts)); }, "Send the link again" }
                    }
                    ShowButton { variant: ButtonVariant::Outline, onclick: move |_| { spawn(send_password_link(email.clone(), toasts)); }, "Set a new password" }
                }
            }
        }
    }
}

#[component]
fn ShowSectionTitle(icon: IconName, title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            div { class: "text-muted-foreground", ShowIcon { name: icon } }
            h3 { class: "font-semibold", "{title}" }
        }
    }
}
