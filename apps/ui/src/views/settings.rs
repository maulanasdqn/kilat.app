use dioxus::prelude::*;

use crate::api::account_calls::send_confirm_link;
use crate::api::account_types::Person;
use crate::api::session::use_session;
use crate::route::Route;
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
use crate::views::phone::ShowPhoneCard;
use crate::views::publish::ShowZoneCard;

async fn send_link_again(toasts: Toasts) {
    match send_confirm_link().await {
        Ok(()) => toasts.show(IconName::CircleCheck, "The link is on its way."),
        Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
    }
}

#[component]
pub fn ShowSettings() -> Element {
    let person = use_session().person();
    let can_write = use_session().can_write();
    let has_person = person.is_some();
    let has_team_page = person
        .as_ref()
        .is_some_and(|person| person.brand.has_team_page);
    rsx! {
        ShowPageHeader { title: "Settings" }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            if let Some(person) = person {
                ShowAccountCard { person }
            }
            ShowBrandCard {}
            if has_team_page {
                ShowTeamCard {}
            }
            if can_write {
                ShowZoneCard {}
                ShowBlogCard {}
                ShowPhoneCard {}
            }
            if has_person {
                ShowMailCard {}
            }
        }
        if has_person {
            Link { to: Route::Help { from: "/settings".to_string() }, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Get help" }
        }
    }
}

#[component]
fn ShowBrandCard() -> Element {
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Store, title: "Your brand" } }
            ShowCardContent { class: "space-y-4",
                p { class: "text-sm text-muted-foreground", "kilat uses it for your posts and your ads" }
                Link { to: Route::OwnBrand { from: String::new() }, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Open my brand" }
                div { ShowBrandAction {} }
            }
        }
    }
}

#[component]
fn ShowTeamCard() -> Element {
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Users, title: "Your team" } }
            ShowCardContent { class: "space-y-4",
                p { class: "text-sm text-muted-foreground", "The people who make posts for your brands" }
                Link { to: Route::Team {}, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Open my team" }
            }
        }
    }
}

#[component]
fn ShowAccountCard(person: Person) -> Element {
    let toasts = use_toasts();
    rsx! {
        ShowCard {
            ShowCardHeader { ShowSectionTitle { icon: IconName::Users, title: "Account" } }
            ShowCardContent { class: "space-y-4",
                p { class: "break-all text-sm font-medium text-foreground", "{person.email}" }
                if !person.is_confirmed {
                    p { class: "text-sm text-muted-foreground", "Confirm your email to share a board, or to follow a shop that kilat does not know yet. Open the link that we sent to you." }
                }
                if !person.is_confirmed {
                    ShowButton { onclick: move |_| { spawn(send_link_again(toasts)); }, "Send the link again" }
                }
                Link { to: Route::OwnAccount {}, class: "inline-flex min-h-11 items-center text-base font-semibold text-foreground hover:underline", "Your account" }
            }
        }
    }
}

#[component]
fn ShowSectionTitle(icon: IconName, title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            div { class: "text-muted-foreground", ShowIcon { name: icon } }
            h2 { class: "font-semibold", "{title}" }
        }
    }
}
