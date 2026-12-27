use dioxus::prelude::*;

use crate::api::project_calls::delete_part;
use crate::api::project_calls::move_status;
use crate::api::project_calls::save_part;
use crate::api::project_calls::PartKind;
use crate::api::project_types::Board;
use crate::api::project_types::PartColor;
use crate::api::project_types::ProjectStatus;
use crate::ui::long_press::ShowLongPress;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::card_sheets::ShowLineField;
use crate::views::projects::label_words::use_part_words;
use crate::views::projects::label_words::ShowColorField;
use crate::views::projects::pick_sheet::list_status_options;
use crate::views::projects::pick_sheet::ShowPickSheet;
use crate::views::projects::words::format_card_count;
use crate::views::projects::words::COLORS;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

fn list_colors(status: Option<&ProjectStatus>) -> Vec<PartColor> {
    let own = status.map(|status| status.color);
    let own = own.filter(|color| !COLORS.contains(color));
    own.into_iter().chain(COLORS).collect()
}

#[component]
pub fn ShowStatusForm(
    board: Board,
    status: Option<ProjectStatus>,
    on_end: EventHandler<()>,
    on_change: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let old = status.as_ref().map(|row| (row.name.clone(), row.color));
    let words = use_part_words(old, PartColor::Purple);
    let id = status.as_ref().map(|status| status.id.clone());
    let project_id = board.project.id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let (project_id, id) = (project_id.clone(), id.clone());
        attempt.start(async move {
            let draft = words.build_draft();
            save_part((&project_id, PartKind::Statuses), id.as_deref(), &draft).await?;
            on_end.call(());
            Ok(())
        });
    };
    rsx! {
        form { class: "flex flex-col gap-4 pb-4", onsubmit: save,
            ShowLineField { id: "status-name", label: "Name", value: words.name }
            ShowColorField { group: "status-color", colors: list_colors(status.as_ref()), color: words.color }
            ShowProblemBox { attempt }
            div { class: "flex gap-3",
                button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Save" }
                if let Some(status) = status.clone().filter(|status| !status.is_fixed) {
                    ShowStatusDelete { board: board.clone(), status, attempt, on_end }
                }
            }
            if let Some(status) = status {
                ShowStatusMoves { board, id: status.id, attempt, on_change }
            }
        }
    }
}

#[component]
fn ShowStatusDelete(
    board: Board,
    status: ProjectStatus,
    attempt: Attempt,
    on_end: EventHandler<()>,
) -> Element {
    let mut is_asked = use_signal(|| false);
    let count = board.list_column(&status.id).len();
    let project = board.project;
    let (project_id, id) = (project.id.clone(), status.id.clone());
    let delete = use_callback(move |to: Option<String>| {
        let (project_id, id) = (project_id.clone(), id.clone());
        attempt.start(async move {
            delete_part((&project_id, PartKind::Statuses), &id, to.as_deref()).await?;
            on_end.call(());
            Ok(())
        });
    });
    let cards = format_card_count(project.template, count);
    let on_choice = move |to| {
        is_asked.set(false);
        delete.call(Some(to));
    };
    rsx! {
        if count == 0 {
            ShowLongPress { label: "Delete", class: SECOND, disabled: attempt.is_running(), on_done: move |()| delete.call(None) }
        } else {
            button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: move |_| is_asked.set(true), "Delete" }
        }
        if is_asked() {
            ShowPickSheet { title: "New status for {cards}, then \"{status.name}\" goes away", options: list_status_options(&project, Some(&status.id)), on_choice, on_close: move |()| is_asked.set(false) }
        }
    }
}

#[component]
fn ShowStatusMoves(
    board: Board,
    id: String,
    attempt: Attempt,
    on_change: EventHandler<()>,
) -> Element {
    let statuses = board.project.statuses;
    let place = statuses.iter().position(|status| status.id == id);
    let place = place.unwrap_or_default();
    let project_id = board.project.id;
    let start = use_callback(move |place: usize| {
        let (project_id, id) = (project_id.clone(), id.clone());
        attempt.start(async move {
            move_status(&project_id, &id, place).await?;
            on_change.call(());
            Ok(())
        });
    });
    let is_last = place + 1 >= statuses.len();
    rsx! {
        div { class: "flex gap-3",
            button { r#type: "button", class: SECOND, disabled: attempt.is_running() || place == 0, onclick: move |_| start.call(place - 1), "Move up" }
            button { r#type: "button", class: SECOND, disabled: attempt.is_running() || is_last, onclick: move |_| start.call(place + 1), "Move down" }
        }
    }
}
