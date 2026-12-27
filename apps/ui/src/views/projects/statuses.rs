use dioxus::prelude::*;

use crate::api::project_calls::load_board;
use crate::api::project_calls::move_status;
use crate::api::project_types::Board;
use crate::api::project_types::ProjectStatus;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::toast::use_toasts;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::status_form::ShowStatusForm;
use crate::views::projects::words::format_small_count;
use crate::views::projects::words::get_template_words;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

const NEW: &str = "new";

#[component]
pub fn ShowStatuses(id: String) -> Element {
    let wanted = id.clone();
    let mut answer = use_api(move || load_board(wanted.clone()));
    let found = answer.read().clone();
    let name = match &found {
        Some(Ok(board)) => board.project.name.clone(),
        _ => "Project".to_string(),
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: Route::Project { id, filter: BoardFilter::default() }, label: name }
            div { class: "flex flex-col gap-1",
                h1 { tabindex: "-1", class: "{TITLE} outline-none", "Statuses" }
                p { class: "text-base leading-6 text-foreground/85", "Tap a status to change its name or color. Drag it to change the order" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(board)) => rsx! { ShowStatusList { board, on_change: move |()| answer.restart() } },
            }
        }
    }
}

#[component]
fn ShowStatusList(board: Board, on_change: EventHandler<()>) -> Element {
    let mut open = use_signal(String::new);
    let dragged = use_signal(String::new);
    let toasts = use_toasts();
    let (template, _) = get_template_words(board.project.template);
    let fixed = board.project.statuses.iter().filter(|row| row.is_fixed);
    let count = fixed.count();
    let on_end = move |()| {
        open.set(String::new());
        on_change.call(());
    };
    let project_id = board.project.id.clone();
    let on_drop = use_callback(move |place: usize| {
        let (project_id, id) = (project_id.clone(), dragged.peek().clone());
        spawn(async move {
            match move_status(&project_id, &id, place).await {
                Ok(_) => on_change.call(()),
                Err(error) => toasts.show_error(&error, || {}),
            }
        });
    });
    rsx! {
        ul { class: "flex flex-col",
            for (place, status) in board.project.statuses.clone().into_iter().enumerate() {
                ShowStatusRow { key: "{status.id}", board: board.clone(), status, open, dragged, on_drop: move |()| on_drop.call(place), on_end, on_change }
            }
        }
        if *open.read() == NEW {
            ShowStatusForm { board, status: None, on_end, on_change }
        } else {
            button { r#type: "button", class: SECOND, onclick: move |_| open.set(NEW.to_string()), "Add a status" }
        }
        p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "You can delete only the statuses that you add. The {format_small_count(count)} from the {template} template stay" }
    }
}

#[component]
fn ShowStatusRow(
    board: Board,
    status: ProjectStatus,
    open: Signal<String>,
    dragged: Signal<String>,
    on_drop: EventHandler<()>,
    on_end: EventHandler<()>,
    on_change: EventHandler<()>,
) -> Element {
    let is_open = *open.read() == status.id;
    let count = board.list_column(&status.id).len();
    let (id, own) = (status.id.clone(), status.id.clone());
    let start = move |event: DragEvent| {
        let _ = event.data_transfer().set_data("text/plain", &own);
        dragged.set(own.clone());
    };
    let select = move |_| open.set(if is_open { String::new() } else { id.clone() });
    let drop = move |event: DragEvent| {
        event.prevent_default();
        on_drop.call(());
    };
    rsx! {
        li { class: "border-b border-border", ondragover: move |event| event.prevent_default(), ondrop: drop,
            button { r#type: "button", class: "flex min-h-14 w-full cursor-pointer items-center gap-4 py-2 text-left text-base font-semibold text-foreground hover:bg-muted/60", draggable: true, aria_expanded: is_open, ondragstart: start, onclick: select,
                span { class: "flex w-3 shrink-0 flex-col gap-1", aria_hidden: true,
                    span { class: "h-0.5 w-full bg-muted-foreground" }
                    span { class: "h-0.5 w-full bg-muted-foreground" }
                }
                ShowDot { color: status.color, class: "size-3" }
                span { class: "min-w-0 flex-1 [overflow-wrap:anywhere]", "{status.name}" }
                span { class: "font-normal text-muted-foreground", "{count}" }
            }
            if is_open {
                ShowStatusForm { board, status, on_end, on_change }
            }
        }
    }
}
