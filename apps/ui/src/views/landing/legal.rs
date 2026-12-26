use dioxus::prelude::*;

use crate::api::public_settings::use_public_settings;
use crate::route::Route;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::TEXT_LINK;

const LINK: &str = "inline-flex min-h-11 items-center hover:text-foreground hover:underline";
const PENDING_PAGE: &str = "This page is not ready yet.";

#[component]
pub fn ShowLegalLinks() -> Element {
    let email = use_public_settings().support_email;
    rsx! {
        nav { aria_label: "About kilat", class: "flex flex-wrap gap-x-6 text-[0.9375rem] text-muted-foreground",
            Link { to: Route::Privacy {}, class: LINK, "Privacy" }
            Link { to: Route::Terms {}, class: LINK, "Terms" }
            if let Some(email) = email {
                a { href: "mailto:{email}", class: LINK, "Questions" }
            }
        }
    }
}

#[component]
pub fn ShowPrivacy() -> Element {
    rsx! { ShowLegalPage { title: "Privacy" } }
}

#[component]
pub fn ShowTerms() -> Element {
    rsx! { ShowLegalPage { title: "Terms" } }
}

#[component]
fn ShowLegalPage(title: &'static str) -> Element {
    rsx! {
        ShowAccountFrame {
            title,
            detail: PENDING_PAGE,
            actions: rsx! {
                Link { to: Route::Dashboard {}, class: TEXT_LINK, "Go to the first page" }
            },
        }
    }
}
