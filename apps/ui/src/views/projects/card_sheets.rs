use dioxus::prelude::*;
use serde_json::json;
use serde_json::Value;

use crate::api::project_calls::update_card;
use crate::api::project_types::ProjectCard;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::words::format_value;
use crate::views::projects::words::get_card_words;
use crate::views::projects::words::parse_value;
use crate::views::publish::MAIN;

const LABEL: &str = "block text-sm font-semibold text-foreground";
const LINE_SIZE: i64 = 120;
const TEXT_SIZE: i64 = 5000;

pub fn save_fields(
    (desk, attempt): (Desk, Attempt),
    (id, body): (String, Value),
    on_close: EventHandler<()>,
) {
    let project_id = desk.board.peek().project.id.clone();
    attempt.start(async move {
        let card = update_card((&project_id, &id), &body).await?;
        desk.save_card(card);
        on_close.call(());
        Ok(())
    });
}

#[component]
pub fn ShowLineField(
    id: &'static str,
    label: String,
    value: Signal<String>,
    #[props(default = "text")] input_mode: &'static str,
) -> Element {
    rsx! {
        div { class: "space-y-2",
            label { r#for: id, class: LABEL, "{label}" }
            input { id, class: FIELD, r#type: "text", inputmode: input_mode, autocomplete: "off", autocapitalize: if input_mode == "email" { "none" }, maxlength: LINE_SIZE, value: "{value}", oninput: move |event| value.set(event.value()) }
        }
    }
}

#[component]
fn ShowFormSheet(
    title: String,
    attempt: Attempt,
    on_save: EventHandler<()>,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(());
    };
    rsx! {
        ShowSheet { label: title.clone(), place: SheetPlace::Front, on_close,
            ShowSheetHead { title, on_close }
            form { class: "flex flex-col gap-4", onsubmit: save,
                {children}
                ShowProblemBox { attempt }
                button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Save" }
            }
        }
    }
}

#[component]
pub fn ShowWordSheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let words = get_card_words(desk.get_project().template);
    let title = use_signal(|| card.title.clone());
    let mut text = use_signal(|| card.text.clone());
    let on_save = move |()| {
        let body = json!({ "title": title(), "text": text() });
        save_fields((desk, attempt), (card.id.clone(), body), on_close);
    };
    rsx! {
        ShowFormSheet { title: "Name and text", attempt, on_save, on_close,
            ShowLineField { id: "edit-title", label: words.title, value: title }
            div { class: "space-y-2",
                label { r#for: "edit-text", class: LABEL, "Text" }
                textarea { id: "edit-text", class: "{FIELD} min-h-32 py-3", rows: 5, maxlength: TEXT_SIZE, value: "{text}", oninput: move |event| text.set(event.value()) }
            }
        }
    }
}

#[component]
pub fn ShowValueSheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let currency = desk.get_project().currency;
    let old = card.value.map(|value| format_value(value, &currency));
    let value = use_signal(|| old.unwrap_or_default());
    let on_save = move |()| match parse_value(&value.peek()) {
        Ok(value) => {
            let body = json!({ "value": value });
            save_fields((desk, attempt), (card.id.clone(), body), on_close);
        }
        Err(text) => attempt.start(async move { Err(Problem::build(text, "")) }),
    };
    rsx! {
        ShowFormSheet { title: "Value", attempt, on_save, on_close,
            ShowLineField { id: "edit-value", label: "Value of the deal in {currency}", value, input_mode: "decimal" }
        }
    }
}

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
