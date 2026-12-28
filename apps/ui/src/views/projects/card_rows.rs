use dioxus::prelude::*;

use crate::api::project_types::Board;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::api::session::use_session;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::day_words::find_day_words;
use crate::views::projects::day_words::format_card_day;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::day_words::DayTurn;
use crate::views::projects::desk::use_desk;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::label_words::ShowLabels;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::format_value;

const ROW: &str = "flex min-h-13 w-full cursor-pointer items-center gap-3 border-b border-border \
    py-2 text-left text-base hover:bg-muted/60";
const EMPTY: &str = "None";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardEdit {
    Words,
    Status,
    Day,
    Value,
    Person,
    Priority,
    Labels,
    Contact,
    Website,
    Email,
}

pub fn list_person_options(board: &Board, own_email: &str) -> Vec<(String, String)> {
    let people = board.people.iter().map(|person| {
        let is_you = person.email == own_email;
        let name = if is_you { "You" } else { &person.email };
        (person.id.clone(), name.to_string())
    });
    people.collect()
}

pub fn use_own_email() -> String {
    let person = use_session().person();
    person.map(|person| person.email).unwrap_or_default()
}

#[component]
pub fn ShowCardRows(card: ProjectCard, on_open: EventHandler<CardEdit>) -> Element {
    let desk = use_desk();
    let own_email = use_own_email();
    let board = desk.board.read();
    let project = &board.project;
    let status = project.find_status(&card.status_id).cloned();
    let people = list_person_options(&board, &own_email);
    let person = people
        .into_iter()
        .find(|(id, _)| Some(id) == card.person_id.as_ref());
    let person = person.map_or_else(|| EMPTY.to_string(), |(_, name)| name);
    let value = card
        .value
        .map(|value| format_value(value, &project.currency));
    rsx! {
        div { class: "flex flex-col",
            ShowCardRow { name: "Status", on_open: move |()| on_open.call(CardEdit::Status),
                if let Some(status) = status {
                    ShowDot { color: status.color }
                    "{status.name}"
                }
            }
            if project.template == ProjectTemplate::Sales {
                ShowCardRow { name: "Value", on_open: move |()| on_open.call(CardEdit::Value), {value.unwrap_or_else(|| EMPTY.to_string())} }
            }
            ShowDayRow { card: card.clone(), on_open }
            ShowCardRow { name: "Who works on it", on_open: move |()| on_open.call(CardEdit::Person), "{person}" }
            ShowCardRow { name: "Priority", on_open: move |()| on_open.call(CardEdit::Priority), "{format_priority(card.priority)}" }
            ShowCardRow { name: "Labels", icon: IconName::Plus, on_open: move |()| on_open.call(CardEdit::Labels),
                ShowLabels { labels: project.list_labels(&card) }
            }
        }
    }
}

#[component]
fn ShowDayRow(card: ProjectCard, on_open: EventHandler<CardEdit>) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let day = format_card_day(&project, &card);
    let words = find_day_words(&project, &card);
    let look = words.map_or("", |words| match words.turn {
        DayTurn::Other => "",
        turn => turn.get_look(),
    });
    rsx! {
        ShowCardRow { name: get_plan_words(project.template).name, on_open: move |()| on_open.call(CardEdit::Day),
            span { class: look, {day.unwrap_or_else(|| EMPTY.to_string())} }
        }
    }
}

#[component]
fn ShowCardRow(
    name: &'static str,
    #[props(default = IconName::ChevronRight)] icon: IconName,
    on_open: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        button { r#type: "button", class: ROW, onclick: move |_| on_open.call(()),
            span { class: "shrink-0 text-muted-foreground", "{name}" }
            span { class: "flex min-w-0 flex-1 flex-wrap items-center justify-end gap-2 text-right font-semibold text-foreground [overflow-wrap:anywhere]", {children} }
            ShowIcon { name: icon, class: "size-4.5 shrink-0 text-muted-foreground" }
        }
    }
}
