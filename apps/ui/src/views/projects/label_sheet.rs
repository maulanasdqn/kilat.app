use dioxus::prelude::*;
use serde_json::json;

use crate::api::project_calls::delete_part;
use crate::api::project_calls::load_board;
use crate::api::project_calls::save_part;
use crate::api::project_calls::PartKind;
use crate::api::project_types::PartColor;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectLabel;
use crate::ui::long_press::ShowLongPress;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::card_sheets::save_fields;
use crate::views::projects::card_sheets::ShowLineField;
use crate::views::projects::desk::use_desk;
use crate::views::projects::label_words::use_part_words;
use crate::views::projects::label_words::ShowColorField;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::words::COLORS;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const EDIT: &str =
    "inline-flex min-h-11 shrink-0 cursor-pointer items-center px-2 text-[0.9375rem] \
    font-semibold text-foreground hover:underline";

#[component]
pub fn ShowLabelSheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let desk = use_desk();
    let mut open = use_signal(|| None::<Option<ProjectLabel>>);
    let labels = desk.get_project().labels;
    let is_first = labels.is_empty();
    rsx! {
        ShowSheet { label: "Labels", place: SheetPlace::Front, on_close,
            ShowSheetHead { title: "Labels", on_close }
            match open() {
                Some(label) => rsx! { ShowLabelForm { label, on_end: move |()| open.set(None) } },
                None if is_first => rsx! { ShowLabelForm { label: None, on_end: move |()| open.set(None) } },
                None => rsx! {
                    div { class: "flex flex-col",
                        for label in labels {
                            ShowLabelRow { key: "{label.id}", card: card.clone(), label, on_edit: move |label| open.set(Some(Some(label))) }
                        }
                    }
                    button { r#type: "button", class: SECOND, onclick: move |_| open.set(Some(None)), "Add a label" }
                },
            }
        }
    }
}

#[component]
fn ShowLabelRow(
    card: ProjectCard,
    label: ProjectLabel,
    on_edit: EventHandler<ProjectLabel>,
) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let is_chosen = card.label_ids.contains(&label.id);
    let own = label.clone();
    let select = move |_| {
        let mut ids = card.label_ids.clone();
        ids.retain(|id| *id != label.id);
        if !is_chosen {
            ids.push(label.id.clone());
        }
        let body = json!({ "label_ids": ids });
        save_fields(
            (desk, attempt),
            (card.id.clone(), body),
            EventHandler::new(|()| {}),
        );
    };
    rsx! {
        div { class: "flex items-center gap-2 border-b border-border",
            label { class: "flex min-h-13 min-w-0 flex-1 cursor-pointer items-center gap-3 py-2 text-base font-semibold text-foreground",
                input { r#type: "checkbox", class: "size-5 shrink-0 accent-primary", checked: is_chosen, disabled: attempt.is_running(), onchange: select }
                ShowDot { color: own.color }
                span { class: "min-w-0 [overflow-wrap:anywhere]", "{own.name}" }
            }
            button { r#type: "button", class: EDIT, aria_label: "Change the label {own.name}", onclick: move |_| on_edit.call(own.clone()), "Change" }
        }
        ShowProblemBox { attempt }
    }
}

#[component]
fn ShowLabelForm(label: Option<ProjectLabel>, on_end: EventHandler<()>) -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let old = label.as_ref().map(|row| (row.name.clone(), row.color));
    let words = use_part_words(old, PartColor::Blue);
    let id = label.map(|label| label.id);
    let own = id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let id = id.clone();
        attempt.start(async move {
            let draft = words.build_draft();
            let pair = (desk.get_project().id, PartKind::Labels);
            let project = save_part((&pair.0, pair.1), id.as_deref(), &draft).await?;
            desk.save_project(project);
            on_end.call(());
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-4", onsubmit: save,
            ShowLineField { id: "label-name", label: "Name of the label", value: words.name }
            ShowColorField { group: "label-color", colors: COLORS.to_vec(), color: words.color }
            ShowProblemBox { attempt }
            div { class: "flex gap-3",
                button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Save" }
                if let Some(id) = own {
                    ShowLabelDelete { id, attempt, on_end }
                }
            }
        }
    }
}

#[component]
fn ShowLabelDelete(id: String, attempt: Attempt, on_end: EventHandler<()>) -> Element {
    let desk = use_desk();
    let delete = move |()| {
        let id = id.clone();
        attempt.start(async move {
            let project_id = desk.get_project().id;
            delete_part((&project_id, PartKind::Labels), &id, None).await?;
            let board = load_board(project_id).await?;
            desk.save_project(board.project);
            on_end.call(());
            Ok(())
        });
    };
    rsx! {
        ShowLongPress { label: "Delete", class: SECOND, disabled: attempt.is_running(), on_done: delete }
    }
}
