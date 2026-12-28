use crate::api::card_events::CardEvent;
use crate::api::card_events::CardStep;
use crate::api::project_types::ProjectPerson;
use crate::views::dates::format_days_ago;

fn get_field_name(field: &str) -> Option<&'static str> {
    let name = match field {
        "title" => "name",
        "text" => "text",
        "priority" => "priority",
        "label_ids" => "labels",
        "person_id" => "person who works on it",
        "contact" => "contact",
        "email" => "email address",
        "value" => "value",
        "day" => "day",
        _ => return None,
    };
    Some(name)
}

fn format_fields(fields: &[String]) -> String {
    let names = fields.iter().filter_map(|field| get_field_name(field));
    let names: Vec<String> = names.map(|name| format!("the {name}")).collect();
    match names.as_slice() {
        [] => "it".to_string(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

pub fn format_person(event: &CardEvent, people: &[ProjectPerson], own_email: &str) -> String {
    let Some(id) = &event.person_id else {
        return "Your API key".to_string();
    };
    match people.iter().find(|person| person.id == *id) {
        Some(person) if person.email == own_email => "You".to_string(),
        Some(person) => person.email.clone(),
        None => "A person who left".to_string(),
    }
}

pub fn format_with_day(words: &str, event: &CardEvent) -> String {
    match format_days_ago(&event.created_at) {
        Some(day) => format!("{words}, {day}"),
        None => words.to_string(),
    }
}

pub fn format_step(person: &str, step: &CardStep) -> Option<String> {
    match step {
        CardStep::Note { .. } => None,
        CardStep::Added { status } => Some(format!("{person} added it to {status}")),
        CardStep::Moved { from, to } => Some(format!("{person} moved it from {from} to {to}")),
        CardStep::Changed { fields } => Some(format!("{person} changed {}", format_fields(fields))),
        CardStep::Emailed { address, .. } => Some(format!("{person} sent an email to {address}")),
        CardStep::SaidNo { address } => Some(format!("{address} said no. {person} wrote it down")),
    }
}

#[cfg(test)]
#[path = "event_words_tests.rs"]
mod tests;
