use dioxus::prelude::*;

use crate::api::project_types::CardPriority;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::day_button::ShowCardDay;
use crate::views::projects::day_button::ShowPickDay;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::list_view::DAY;
use crate::views::projects::list_view::LABEL;
use crate::views::projects::list_view::NAME;
use crate::views::projects::list_view::NUMBER;
use crate::views::projects::list_view::PERSON;
use crate::views::projects::list_view::PRIORITY;
use crate::views::projects::list_view::VALUE;
use crate::views::projects::smaller_words::ShowFamily;
use crate::views::projects::words::format_number;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::format_value;
use crate::views::projects::words::get_priority_look;

pub const HOVER: &str = "min-h-6 opacity-0 group-focus-within:opacity-100 group-hover:opacity-100 \
    focus-visible:opacity-100 pointer-coarse:opacity-100";
const CELL: &str = "relative z-10 cursor-pointer rounded";

#[component]
pub fn ShowListRow(card: ProjectCard) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let value = card
        .value
        .map(|value| format_value(value, &project.currency));
    let id = card.id.clone();
    rsx! {
        div { class: "group relative flex h-11 items-center gap-4 rounded px-3 text-sm text-foreground/85 hover:bg-muted",
            span { class: "{NUMBER} text-[0.8125rem] text-muted-foreground", "{format_number(&project, &card)}" }
            div { class: "{NAME} flex items-center gap-2",
                ShowStatusDot { card: card.clone() }
                button { r#type: "button", class: "min-w-0 flex-1 cursor-pointer truncate text-left text-[0.9375rem] font-semibold text-foreground outline-none after:absolute after:inset-0 after:rounded focus-visible:after:ring-2 focus-visible:after:ring-ring", title: "{card.title}", onclick: move |_| desk.open(DeskSheet::Card(id.clone())), "{card.title}" }
                ShowFamily { card: card.clone(), class: "text-[0.8125rem]" }
            }
            ShowRowLabel { card: card.clone() }
            ShowRowPriority { card: card.clone() }
            if project.template == ProjectTemplate::Sales {
                span { class: VALUE, {value.unwrap_or_default()} }
            }
            div { class: DAY,
                if card.day.is_some() {
                    ShowCardDay { card: card.clone() }
                } else {
                    ShowPickDay { card: card.clone(), class: HOVER }
                }
            }
            ShowRowPerson { card: card.clone() }
        }
    }
}

#[component]
fn ShowStatusDot(card: ProjectCard) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let Some(status) = project.find_status(&card.status_id).cloned() else {
        return rsx! {};
    };
    let label = format!("Status of {}: {}", card.title, status.name);
    rsx! {
        button { id: "status-{card.id}", r#type: "button", class: "{CELL} -ml-1.5 grid size-6 shrink-0 place-items-center hover:bg-foreground/15", title: "Move it to another status", aria_label: label, aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Move(card.id.clone())),
            ShowDot { color: status.color }
        }
    }
}

#[component]
fn ShowRowLabel(card: ProjectCard) -> Element {
    let desk = use_desk();
    let labels = desk.board.read().project.list_labels(&card);
    let names: Vec<&str> = labels.iter().map(|label| label.name.as_str()).collect();
    let names = names.join(", ");
    let more = labels.len().saturating_sub(1);
    rsx! {
        span { class: "{LABEL} flex items-center gap-2", title: "{names}",
            if let Some(label) = labels.first() {
                ShowDot { color: label.color, class: "size-2" }
                span { class: "truncate", "{label.name}" }
                if more > 0 {
                    span { class: "shrink-0 text-muted-foreground", aria_label: "{more} more", "+{more}" }
                }
            }
        }
    }
}

#[component]
fn ShowRowPriority(card: ProjectCard) -> Element {
    let desk = use_desk();
    let is_empty = card.priority == CardPriority::None;
    let name = format_priority(card.priority);
    let label = format!("Priority of {}: {name}", card.title);
    let (look, text) = if is_empty {
        (HOVER, "Pick one")
    } else {
        (get_priority_look(card.priority), name)
    };
    let line = if is_empty { "underline" } else { "" };
    rsx! {
        div { class: PRIORITY,
            button { r#type: "button", class: "{CELL} min-h-6 whitespace-nowrap text-left hover:underline {look} {line}", aria_label: label, aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Pick(card.id.clone(), CardEdit::Priority)), "{text}" }
        }
    }
}

#[component]
fn ShowRowPerson(card: ProjectCard) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let mut people = board.people.iter();
    let person = people.find(|person| Some(&person.id) == card.person_id.as_ref());
    let email = person.map(|person| person.email.clone());
    let name = email.clone().unwrap_or_else(|| "None".to_string());
    let label = format!("Who works on {}: {name}", card.title);
    let look = if email.is_some() {
        "bg-foreground/20"
    } else {
        HOVER
    };
    rsx! {
        div { class: PERSON,
            button { r#type: "button", class: "{CELL} grid size-6 place-items-center rounded-full text-xs font-bold uppercase text-foreground hover:ring-2 hover:ring-foreground/40 {look}", title: "{name}", aria_label: label, aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Pick(card.id.clone(), CardEdit::Person)),
                if let Some(email) = email {
                    {email.get(..1).unwrap_or_default()}
                } else {
                    ShowIcon { name: IconName::Plus, class: "size-4" }
                }
            }
        }
    }
}
