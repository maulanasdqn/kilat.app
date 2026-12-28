use dioxus::prelude::*;
use serde_json::json;
use serde_json::Value;

use crate::api::client::ApiError;
use crate::api::project_calls::delete_card;
use crate::api::project_calls::load_card;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::api::session::use_api;
use crate::ui::long_press::ShowLongPress;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorCard;
use crate::views::projects::board::ShowMoveSheet;
use crate::views::projects::card_head::ShowCardWords;
use crate::views::projects::card_head::ShowPanelHead;
use crate::views::projects::card_head::LINK;
use crate::views::projects::card_rows::list_person_options;
use crate::views::projects::card_rows::use_own_email;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::card_rows::ShowCardRows;
use crate::views::projects::card_sheets::save_fields;
use crate::views::projects::card_sheets::ShowContactSheet;
use crate::views::projects::card_sheets::ShowValueSheet;
use crate::views::projects::card_sheets::ShowWordSheet;
use crate::views::projects::day_sheet::ShowDaySheet;
use crate::views::projects::desk::use_desk;
use crate::views::projects::label_sheet::ShowLabelSheet;
use crate::views::projects::notes::ShowNotes;
use crate::views::projects::pick_sheet::PickOption;
use crate::views::projects::pick_sheet::ShowPickSheet;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::get_card_words;
use crate::views::projects::words::PRIORITIES;
use crate::views::publish::SECOND;

fn use_full_card(id: String) -> Resource<Result<(), ApiError>> {
    let desk = use_desk();
    use_api(move || {
        let (project_id, id) = (desk.board.peek().project.id.clone(), id.clone());
        async move {
            let card = load_card(&project_id, &id).await?;
            desk.save_card(card);
            Ok(())
        }
    })
}

#[component]
pub fn ShowCardPanel(id: String) -> Element {
    let desk = use_desk();
    let mut edit = use_signal(|| None::<CardEdit>);
    let answer = use_full_card(id.clone());
    let found = desk.board.read().find_card(&id).cloned();
    let Some(card) = found else {
        return rsx! {};
    };
    let project = desk.get_project();
    let answer = answer.read().clone();
    let is_loaded = answer == Some(Ok(()));
    rsx! {
        ShowSheet { label: card.title.clone(), place: SheetPlace::Side, on_close: move |()| desk.close(),
            ShowPanelHead { card: card.clone() }
            div { class: "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-8 pt-3",
                ShowCardWords { card: card.clone(), is_loaded, on_open: move |()| edit.set(Some(CardEdit::Words)) }
                if let Some(Err(error)) = answer {
                    ShowErrorCard { error }
                }
                ShowCardRows { card: card.clone(), on_open: move |kind| edit.set(Some(kind)) }
                if project.template == ProjectTemplate::Sales {
                    ShowContact { card: card.clone(), on_open: move |()| edit.set(Some(CardEdit::Contact)) }
                }
                if is_loaded {
                    ShowNotes { id: card.id.clone() }
                }
                ShowDelete { id: card.id.clone() }
            }
        }
        if let Some(kind) = edit() {
            ShowEditSheet { kind, card, on_close: move |()| edit.set(None) }
        }
    }
}

#[component]
fn ShowContact(card: ProjectCard, on_open: EventHandler<()>) -> Element {
    let is_empty = card.contact.is_empty() && card.email.is_empty();
    rsx! {
        section { class: "flex flex-col gap-3",
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-xl font-bold leading-7 text-foreground", "Contact" }
                button { r#type: "button", class: LINK, aria_label: if is_empty { "Add a contact" } else { "Change the contact" }, onclick: move |_| on_open.call(()), if is_empty { "Add" } else { "Change" } }
            }
            if !is_empty {
                div { class: "flex flex-col gap-3 rounded-lg bg-muted p-4 [overflow-wrap:anywhere]",
                    div {
                        if !card.contact.is_empty() {
                            p { class: "text-base font-semibold leading-6 text-foreground", "{card.contact}" }
                        }
                        if !card.email.is_empty() {
                            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{card.email}" }
                        }
                    }
                    if !card.email.is_empty() {
                        a { class: SECOND, href: "mailto:{card.email}", "Write an email" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowDelete(id: String) -> Element {
    let attempt = use_attempt();
    let desk = use_desk();
    let project = desk.get_project();
    let words = get_card_words(project.template);
    let start = move |()| {
        let (project_id, id) = (project.id.clone(), id.clone());
        attempt.start(async move {
            delete_card(&project_id, &id).await?;
            desk.close();
            desk.remove_card(&id);
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        ShowLongPress { label: words.delete, class: "{LINK} -mx-2 self-start rounded-md px-2 text-foreground/85", disabled: attempt.is_running(), on_done: start }
    }
}

fn build_person_body(id: &str) -> Value {
    json!({ "person_id": Some(id).filter(|id| !id.is_empty()) })
}

fn list_priority_options() -> Vec<PickOption> {
    let options = PRIORITIES.iter().map(|priority| PickOption {
        id: format_priority(*priority).to_lowercase(),
        label: format_priority(*priority).to_string(),
        color: None,
    });
    options.collect()
}

#[component]
fn ShowEditSheet(kind: CardEdit, card: ProjectCard, on_close: EventHandler<()>) -> Element {
    match kind {
        CardEdit::Words => rsx! { ShowWordSheet { card, on_close } },
        CardEdit::Status => rsx! { ShowMoveSheet { id: card.id, on_close } },
        CardEdit::Day => rsx! { ShowDaySheet { card, on_close } },
        CardEdit::Value => rsx! { ShowValueSheet { card, on_close } },
        CardEdit::Labels => rsx! { ShowLabelSheet { card, on_close } },
        CardEdit::Contact => rsx! { ShowContactSheet { card, on_close } },
        CardEdit::Person | CardEdit::Priority => rsx! { ShowChoiceSheet { kind, card, on_close } },
    }
}

#[component]
fn ShowChoiceSheet(kind: CardEdit, card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let desk = use_desk();
    let attempt = use_attempt();
    let own_email = use_own_email();
    let is_person = kind == CardEdit::Person;
    let (title, options, chosen) = if is_person {
        let people = list_person_options(&desk.board.read(), &own_email);
        let empty = (String::new(), "None".to_string());
        let options = people.into_iter().chain([empty]);
        let options = options.map(|(id, label)| PickOption {
            id,
            label,
            color: None,
        });
        ("Who works on it", options.collect(), card.person_id.clone())
    } else {
        let chosen = format_priority(card.priority).to_lowercase();
        ("Priority", list_priority_options(), Some(chosen))
    };
    let on_choice = move |id: String| {
        let body = if is_person {
            build_person_body(&id)
        } else {
            json!({ "priority": id })
        };
        save_fields((desk, attempt), (card.id.clone(), body), on_close);
    };
    rsx! {
        ShowPickSheet { title, options, chosen: chosen.unwrap_or_default(), attempt, on_choice, on_close }
    }
}
