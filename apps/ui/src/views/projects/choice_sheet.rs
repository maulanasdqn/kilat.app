use dioxus::prelude::*;
use serde_json::json;
use serde_json::Value;

use crate::api::project_types::ProjectCard;
use crate::views::account::attempt::use_attempt;
use crate::views::projects::card_rows::list_person_options;
use crate::views::projects::card_rows::use_own_email;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::card_sheets::save_fields;
use crate::views::projects::desk::use_desk;
use crate::views::projects::pick_sheet::PickOption;
use crate::views::projects::pick_sheet::ShowPickSheet;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::PRIORITIES;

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
pub fn ShowOpenChoice(id: String, kind: CardEdit) -> Element {
    let desk = use_desk();
    let card = desk.board.read().find_card(&id).cloned();
    match card {
        Some(card) => {
            rsx! { ShowChoiceSheet { kind, card, on_close: move |()| desk.close() } }
        }
        None => rsx! {},
    }
}

#[component]
pub fn ShowChoiceSheet(kind: CardEdit, card: ProjectCard, on_close: EventHandler<()>) -> Element {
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
