use dioxus::prelude::*;
use serde_json::json;

use crate::api::project_types::ProjectCard;
use crate::views::account::attempt::use_attempt;
use crate::views::projects::card_sheets::save_fields;
use crate::views::projects::card_sheets::ShowFormSheet;
use crate::views::projects::card_sheets::ShowLineField;
use crate::views::projects::desk::use_desk;

#[component]
pub fn ShowContactSheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let contact = use_signal(|| card.contact.clone());
    let email = use_signal(|| card.email.clone());
    let on_save = move |()| {
        let body = json!({ "contact": contact(), "email": email() });
        save_fields((desk, attempt), (card.id.clone(), body), on_close);
    };
    rsx! {
        ShowFormSheet { title: "Contact", attempt, on_save, on_close,
            ShowLineField { id: "edit-contact", label: "Name or work of the contact", value: contact }
            ShowLineField { id: "edit-email", label: "Email", value: email, input_mode: "email" }
        }
    }
}

#[component]
pub fn ShowWebsiteSheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let website = use_signal(|| card.website.clone().unwrap_or_default());
    let on_save = move |()| {
        let body = json!({ "website": website() });
        save_fields((desk, attempt), (card.id.clone(), body), on_close);
    };
    rsx! {
        ShowFormSheet { title: "Website", attempt, on_save, on_close,
            ShowLineField { id: "edit-website", label: "Website of {card.title}", value: website, input_mode: "url", hint: "theirshop.com" }
        }
    }
}
