use dioxus::prelude::*;

use crate::api::sales_calls::ContactState;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::views::account::fields::FIELD;

use super::company_row::CompanyRow;
use super::company_row::RowState;
use super::CompanyRows;

const FOCUS_MILLIS: u32 = 60;
const LINE_SIZE: i64 = 120;
const ACTION: &str = "-my-1 inline-flex min-h-11 w-fit cursor-pointer items-center \
    text-[0.9375rem] font-semibold text-foreground underline underline-offset-4";

fn find_look(row: &CompanyRow) -> &'static str {
    if row.state == RowState::Waiting {
        return "animate-pulse text-muted-foreground";
    }
    match row.find_contact_state() {
        Some(ContactState::Found) => "text-foreground/85",
        Some(ContactState::Missing) if row.email.is_empty() => "text-warning",
        _ => "text-muted-foreground",
    }
}

#[component]
pub fn ShowFoundRow(
    rows: CompanyRows,
    place: usize,
    row: CompanyRow,
    names: (String, String),
    on_again: EventHandler<usize>,
) -> Element {
    let mut rows = rows;
    let title = row.get_title();
    let can_choose = row.can_choose();
    let name_look = if can_choose {
        "text-foreground"
    } else {
        "text-muted-foreground"
    };
    let id = format!("company-{place}");
    rsx! {
        div { class: "grid size-6 shrink-0 place-items-center",
            if can_choose {
                input { id: "{id}", class: "size-6 cursor-pointer accent-primary", r#type: "checkbox", checked: row.is_chosen, onchange: move |event| rows.write()[place].is_chosen = event.checked() }
            }
        }
        div { class: "flex min-w-0 flex-1 flex-col",
            if can_choose {
                label { r#for: "{id}", class: "cursor-pointer text-base font-semibold leading-6 [overflow-wrap:anywhere] {name_look}", "{title}" }
            } else {
                p { class: "text-base font-semibold leading-6 [overflow-wrap:anywhere] {name_look}", "{title}" }
            }
            p { class: "text-[0.9375rem] leading-[1.375rem] [overflow-wrap:anywhere] {find_look(&row)}", "{row.format_line(&names)}" }
            if row.can_try() {
                button { r#type: "button", class: ACTION, aria_label: "Try {title} again", onclick: move |_| on_again.call(place), "Try again" }
            }
            if can_choose && row.find_contact_state() != Some(ContactState::Found) {
                ShowAddressField { rows, place, email: row.email.clone(), title }
            }
        }
    }
}

#[component]
fn ShowAddressField(rows: CompanyRows, place: usize, email: String, title: String) -> Element {
    let mut rows = rows;
    let mut is_open = use_signal(|| false);
    let id = format!("company-email-{place}");
    let field = id.clone();
    let start = move |_| {
        let field = field.clone();
        is_open.set(true);
        spawn(async move {
            wait_for_millis(FOCUS_MILLIS).await;
            move_to_field(&field);
        });
    };
    let save = move |event: FormEvent| {
        let mut rows = rows.write();
        let row = &mut rows[place];
        row.email = event.value();
        row.is_chosen = !row.email.trim().is_empty();
    };
    rsx! {
        if is_open() {
            input { id: "{id}", class: "{FIELD} mt-2", r#type: "text", inputmode: "email", autocomplete: "off", autocapitalize: "none", spellcheck: false, maxlength: LINE_SIZE, aria_label: "Email address of {title}", value: "{email}", oninput: save }
        } else {
            button { r#type: "button", class: ACTION, aria_label: "Add an address for {title}", onclick: start, "Add an address" }
        }
    }
}
