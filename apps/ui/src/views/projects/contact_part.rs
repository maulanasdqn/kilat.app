use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::views::projects::card_head::LINK;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::email::ShowEmailPart;

const NOTE: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";

#[component]
pub fn ShowContact(card: ProjectCard, on_open: EventHandler<CardEdit>) -> Element {
    let is_empty = card.contact.is_empty() && card.email.is_empty() && card.website.is_none();
    rsx! {
        section { class: "flex flex-col gap-3",
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-xl font-bold leading-7 text-foreground", "Contact" }
                button { r#type: "button", class: LINK, aria_label: if is_empty { "Add a contact" } else { "Change the contact" }, onclick: move |_| on_open.call(CardEdit::Contact), if is_empty { "Add" } else { "Change" } }
            }
            if !is_empty {
                div { class: "flex flex-col gap-3 rounded-lg bg-muted p-4 [overflow-wrap:anywhere]",
                    div {
                        if !card.contact.is_empty() {
                            p { class: "text-base font-semibold leading-6 text-foreground", "{card.contact}" }
                        }
                        if !card.email.is_empty() {
                            p { class: NOTE, "{card.email}" }
                        }
                        ShowWebsite { website: card.website.clone(), on_open: move |()| on_open.call(CardEdit::Website) }
                    }
                    if !card.email.is_empty() {
                        for (email , website) in [(card.email.clone(), card.website.clone())] {
                            ShowEmailPart { key: "{email} {website:?}", card: card.clone(), on_open: move |()| on_open.call(CardEdit::Email) }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowWebsite(website: Option<String>, on_open: EventHandler<()>) -> Element {
    let (text, label) = match website {
        Some(_) => ("Change", "Change the website"),
        None => ("Add a website", "Add a website"),
    };
    rsx! {
        div { class: "flex min-h-11 items-center justify-between gap-3",
            if let Some(website) = website {
                p { class: "{NOTE} min-w-0", "{website}" }
            }
            button { r#type: "button", class: "{LINK} shrink-0", aria_label: label, onclick: move |_| on_open.call(()), "{text}" }
        }
    }
}
