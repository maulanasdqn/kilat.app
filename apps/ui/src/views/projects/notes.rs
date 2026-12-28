use std::collections::HashMap;

use dioxus::prelude::*;

use crate::api::card_events::add_note;
use crate::api::card_events::delete_note;
use crate::api::card_events::list_events;
use crate::api::card_events::CardEvent;
use crate::api::card_events::CardStep;
use crate::api::client::ApiError;
use crate::api::session::use_api;
use crate::browser::move_to_field;
use crate::browser::wait_for_look;
use crate::ui::long_press::ShowLongPress;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::load_state::ShowErrorCard;
use crate::views::projects::card_head::LINK;
use crate::views::projects::card_rows::use_own_email;
use crate::views::projects::desk::use_desk;
use crate::views::projects::event_words::format_person;
use crate::views::projects::event_words::format_step;
use crate::views::projects::event_words::format_with_day;
use crate::views::publish::SECOND;

const READ_MILLIS: u32 = 15_000;
const NOTE_FIELD: &str = "card-note";
const NOTE_SIZE: i64 = 2000;

static OPEN_NOTES: GlobalSignal<HashMap<String, String>> = Signal::global(HashMap::new);

type HistoryLine = (String, String, Option<String>);
type EventAnswer = Resource<Result<Vec<CardEvent>, ApiError>>;

fn find_email(step: &CardStep) -> Option<String> {
    match step {
        CardStep::Emailed { subject, text, .. } => Some(format!("{subject}\n\n{text}")),
        _ => None,
    }
}

fn save_open_note(card_id: &str, text: &str) {
    let mut notes = OPEN_NOTES.write();
    if text.trim().is_empty() {
        notes.remove(card_id);
    } else {
        notes.insert(card_id.to_string(), text.to_string());
    }
}

fn use_events(pair: (String, String)) -> EventAnswer {
    let desk = use_desk();
    let id = pair.1.clone();
    let card = use_memo(move || desk.board.read().find_card(&id).cloned());
    let read = pair.clone();
    let mut answer = use_api(move || {
        let _ = card.read();
        let pair = read.clone();
        async move { list_events((&pair.0, &pair.1)).await }
    });
    use_future(move || {
        let pair = pair.clone();
        async move {
            loop {
                wait_for_look(READ_MILLIS).await;
                if let Ok(events) = list_events((&pair.0, &pair.1)).await {
                    answer.set(Some(Ok(events)));
                }
            }
        }
    });
    answer
}

#[component]
pub fn ShowNotes(id: String) -> Element {
    let desk = use_desk();
    let attempt = use_attempt();
    let project_id = use_hook(|| desk.board.peek().project.id.clone());
    let pair = (project_id, id);
    let mut answer = use_events(pair.clone());
    let events = answer.read().clone();
    let on_change = use_callback(move |()| answer.restart());
    let note_pair = pair.clone();
    let on_delete = move |id: String| {
        let pair = note_pair.clone();
        attempt.start(async move {
            delete_note((&pair.0, &pair.1), &id).await?;
            on_change.call(());
            move_to_field(NOTE_FIELD);
            Ok(())
        });
    };
    rsx! {
        section { class: "flex flex-col gap-3",
            h3 { class: "text-xl font-bold leading-7 text-foreground", "Notes" }
            match events {
                Some(Ok(events)) => rsx! {
                    for event in events.iter().filter(|event| matches!(event.step, CardStep::Note { .. })).cloned() {
                        ShowNote { key: "{event.id}", event, attempt, on_delete: on_delete.clone() }
                    }
                    ShowNoteForm { pair, attempt, on_change }
                    ShowHistory { events }
                },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                None => rsx! {},
            }
        }
    }
}

#[component]
fn ShowNote(event: CardEvent, attempt: Attempt, on_delete: EventHandler<String>) -> Element {
    let desk = use_desk();
    let own_email = use_own_email();
    let person = format_person(&event, &desk.board.read().people, &own_email);
    let is_own = person == "You";
    let head = format_with_day(&person, &event);
    let CardStep::Note { text } = event.step else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex flex-col gap-1 [overflow-wrap:anywhere]",
            div { class: "flex items-center justify-between gap-3",
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{head}" }
                if is_own {
                    ShowLongPress { label: "Delete", class: "{LINK} -mx-2 shrink-0 rounded-md px-2 text-foreground/85", disabled: attempt.is_running(), on_done: move |()| on_delete.call(event.id.clone()) }
                }
            }
            p { class: "whitespace-pre-line text-base leading-6 text-foreground", "{text}" }
        }
    }
}

#[component]
fn ShowNoteForm(pair: (String, String), attempt: Attempt, on_change: EventHandler<()>) -> Element {
    let card_id = pair.1.clone();
    let mut text = use_signal(|| OPEN_NOTES.peek().get(&card_id).cloned().unwrap_or_default());
    let has_text = !text.read().trim().is_empty();
    let size = if has_text { "min-h-32" } else { "min-h-13" };
    let save = move |event: FormEvent| {
        event.prevent_default();
        let pair = pair.clone();
        attempt.start(async move {
            add_note((&pair.0, &pair.1), &text()).await?;
            text.set(String::new());
            save_open_note(&pair.1, "");
            move_to_field(NOTE_FIELD);
            on_change.call(());
            Ok(())
        });
    };
    let write = move |event: FormEvent| {
        text.set(event.value());
        save_open_note(&card_id, &event.value());
    };
    rsx! {
        form { class: "flex flex-col gap-3", onsubmit: save,
            textarea { id: NOTE_FIELD, class: "{FIELD} py-3 {size}", aria_label: "Write a note", placeholder: "Write a note", maxlength: NOTE_SIZE, value: "{text}", oninput: write }
            ShowProblemBox { attempt }
            if has_text {
                button { r#type: "submit", class: SECOND, disabled: attempt.is_running(), "Save the note" }
            }
        }
    }
}

#[component]
fn ShowHistory(events: Vec<CardEvent>) -> Element {
    let desk = use_desk();
    let own_email = use_own_email();
    let mut is_open = use_signal(|| false);
    let board = desk.board.read();
    let lines = events.iter().rev().filter_map(|event| {
        let person = format_person(event, &board.people, &own_email);
        let line = format_step(&person, &event.step)?;
        Some((
            event.id.clone(),
            format_with_day(&line, event),
            find_email(&event.step),
        ))
    });
    let lines: Vec<HistoryLine> = lines.collect();
    if lines.is_empty() {
        return rsx! {};
    }
    rsx! {
        button { r#type: "button", class: "{LINK} -mx-2 self-start rounded-md px-2 text-foreground/85", aria_expanded: is_open(), onclick: move |_| is_open.toggle(),
            if is_open() { "Hide the history" } else { "Show the history" }
        }
        if is_open() {
            ul { class: "flex flex-col gap-2 text-[0.9375rem] leading-[1.375rem] text-muted-foreground [overflow-wrap:anywhere]",
                for (id, line, email) in lines {
                    li { key: "{id}",
                        "{line}"
                        if let Some(email) = email {
                            details {
                                summary { class: "min-h-8 cursor-pointer py-1 font-semibold text-foreground/85 hover:underline", "Show the email" }
                                p { class: "whitespace-pre-line border-l-2 border-border py-1 pl-3 text-foreground/85", "{email}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
