use dioxus::prelude::*;

use crate::api::sales_calls::CompanyContact;
use crate::api::sales_calls::ContactState;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::fields::FIELD;

use super::sales_words::format_contact;
use super::sales_words::format_page;

const LINE_SIZE: i64 = 120;
const FOCUS_MILLIS: u32 = 60;
const ROW: &str = "flex flex-col gap-1 px-4 py-3";
const NAME: &str = "text-[0.9375rem] text-muted-foreground";
const VALUE: &str = "min-w-0 flex-1 text-base text-foreground [overflow-wrap:anywhere]";
const NOTE: &str = "text-[0.9375rem] leading-6 text-muted-foreground";
const CHANGE: &str = "-my-2 inline-flex min-h-11 shrink-0 cursor-pointer items-center \
    text-[0.9375rem] font-semibold text-foreground underline underline-offset-4";

#[derive(Clone, Copy, PartialEq)]
pub struct CompanyField {
    pub id: &'static str,
    pub label: &'static str,
    pub input_mode: &'static str,
}

#[component]
pub fn ShowCompanyRow(field: CompanyField, value: Signal<String>, children: Element) -> Element {
    let mut is_open = use_signal(|| false);
    let CompanyField {
        id,
        label,
        input_mode,
    } = field;
    let is_plain = input_mode != "text";
    let verb = if value.read().is_empty() {
        "Add"
    } else {
        "Change"
    };
    let start = move |_| {
        is_open.set(true);
        spawn(async move {
            wait_for_millis(FOCUS_MILLIS).await;
            move_to_field(id);
        });
    };
    rsx! {
        div { class: ROW,
            if is_open() {
                label { r#for: id, class: NAME, "{label}" }
                input { id, class: FIELD, r#type: "text", inputmode: input_mode, autocomplete: "off", autocapitalize: if is_plain { "none" }, spellcheck: !is_plain, maxlength: LINE_SIZE, value: "{value}", oninput: move |event| value.set(event.value()) }
            } else {
                p { class: NAME, "{label}" }
                div { class: "flex items-center gap-3",
                    p { class: VALUE, if value.read().is_empty() { "None" } else { "{value}" } }
                    button { r#type: "button", class: CHANGE, aria_label: "{verb} the {label.to_lowercase()}", onclick: start, "{verb}" }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn ShowContactLine(
    contact: Option<CompanyContact>,
    email: String,
    on_again: EventHandler<()>,
) -> Element {
    let line = format_contact(contact.as_ref());
    let found = contact.as_ref();
    let is_unread = found.is_some_and(|row| row.state == ContactState::Unread);
    let source = found.filter(|row| row.address.as_ref() == Some(&email));
    let source = source.and_then(|row| Some((row.page?, row.page_url.clone()?)));
    rsx! {
        div { role: "status", class: "empty:hidden",
            if !line.is_empty() {
                p { class: NOTE, "{line}" }
            }
        }
        if let Some((page, url)) = source {
            a { class: "-my-1 inline-flex min-h-11 w-fit items-center gap-1.5 text-[0.9375rem] text-muted-foreground underline underline-offset-4 hover:text-foreground", href: "{url}", target: "_blank", rel: "noopener noreferrer",
                "{format_page(page)}"
                ShowIcon { name: IconName::ExternalLink, class: "size-3.5" }
            }
        }
        if is_unread {
            button { r#type: "button", class: "{CHANGE} my-0 w-fit", onclick: move |_| on_again.call(()), "Try again" }
        }
    }
}

#[component]
pub fn ShowKnownFacts(lines: Vec<String>) -> Element {
    if lines.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: ROW,
            p { class: NAME, "What kilat knows" }
            for line in lines {
                p { key: "{line}", class: "text-base leading-6 text-foreground", "{line}" }
            }
        }
    }
}
