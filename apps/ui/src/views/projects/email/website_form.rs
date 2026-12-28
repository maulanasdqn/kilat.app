use dioxus::prelude::*;

use crate::api::card_emails::EmailDesk;
use crate::api::card_emails::EmailWish;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::projects::email::email_page::EmailWork;
use crate::views::projects::email::email_page::BODY;
use crate::views::projects::email::email_page::NOTE;
use crate::views::projects::email::email_page::TITLE;
use crate::views::projects::email::email_words::format_turn;
use crate::views::projects::email::email_words::format_website_line;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const WEBSITE_FIELD: &str = "company-website";
const WEBSITE_LINE: &str = "company-website-line";
const ADDRESS_SIZE: i64 = 300;

fn build_wish(website: String) -> EmailWish {
    EmailWish {
        website: Some(website),
        ..EmailWish::default()
    }
}

#[component]
pub fn ShowWebsiteForm(desk: EmailDesk, work: EmailWork) -> Element {
    let price = desk.price.unwrap_or_default();
    let turn = format_turn(desk.get_turn());
    let line = format_website_line(desk.website.as_deref());
    let mut website = use_signal(|| desk.website.unwrap_or_default());
    let is_busy = work.attempt.is_running();
    let save = move |event: FormEvent| {
        event.prevent_default();
        work.on_write.call(build_wish(website()));
    };
    rsx! {
        form { class: BODY, onsubmit: save,
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "What is their website?" }
                p { id: WEBSITE_LINE, class: "{NOTE} [overflow-wrap:anywhere]", role: "status", "{line}" }
            }
            div { class: "flex flex-col gap-2",
                label { r#for: WEBSITE_FIELD, class: "text-sm font-semibold text-foreground", "Website" }
                input { id: WEBSITE_FIELD, class: FIELD, r#type: "text", inputmode: "url", autocomplete: "off", autocapitalize: "none", spellcheck: false, placeholder: "theirshop.com", maxlength: ADDRESS_SIZE, aria_describedby: WEBSITE_LINE, value: "{website}", oninput: move |event| website.set(event.value()) }
            }
            ShowProblemBox { attempt: work.attempt }
            div { class: "flex flex-col gap-2",
                button { r#type: "submit", class: MAIN, disabled: is_busy || website.read().trim().is_empty(), "Write the {turn}" }
                button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| work.on_write.call(build_wish(String::new())), "They have no website" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "It uses {price} credits. You read it and send it" }
            }
        }
    }
}
