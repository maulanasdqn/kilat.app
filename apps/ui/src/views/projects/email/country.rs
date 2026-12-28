use dioxus::prelude::*;

use crate::api::card_emails::EmailWish;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::email::email_page::EmailWork;
use crate::views::projects::email::email_page::BODY;
use crate::views::projects::email::email_page::NOTE;
use crate::views::projects::email::email_page::TITLE;
use crate::views::projects::email::email_words::format_country_line;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

#[component]
pub fn ShowCountry(
    title: String,
    website: Option<String>,
    work: EmailWork,
    on_close: EventHandler<()>,
) -> Element {
    let is_busy = work.attempt.is_running();
    let line = format_country_line(website.as_deref());
    let wish = || EmailWish {
        is_in_us: true,
        ..EmailWish::default()
    };
    rsx! {
        div { class: BODY,
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "Is {title} in the US?" }
                p { class: NOTE, "{line}" }
            }
            ShowProblemBox { attempt: work.attempt }
            div { class: "flex flex-col gap-2",
                button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| work.on_write.call(wish()), "Yes, write the email" }
                button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_close.call(()), "No, or I do not know" }
            }
        }
    }
}
