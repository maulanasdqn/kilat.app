use dioxus::prelude::*;

use crate::api::project_types::CardPriority;
use crate::api::project_types::CardTurn;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectStatus;
use crate::views::projects::day_button::ShowCardDay;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::filter_parts::ShowNoMatch;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::person_mark::ShowPersonMark;
use crate::views::projects::smaller_words::format_family;
use crate::views::projects::smaller_words::ShowFamily;
use crate::views::projects::words::format_card_line;
use crate::views::projects::words::format_number;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::get_priority_look;

const CARD: &str =
    "relative flex w-full shrink-0 cursor-pointer flex-col gap-1 rounded-lg bg-muted p-3 \
    text-left hover:bg-foreground/15";
const NAME: &str = "block w-full cursor-pointer text-left text-[0.9375rem] font-semibold \
    leading-[1.375rem] text-foreground outline-none [overflow-wrap:anywhere] after:absolute \
    after:inset-0 after:rounded-lg focus-visible:after:ring-2 focus-visible:after:ring-ring";

const LAST_PLACE: usize = 2_000;

#[derive(Clone, Copy, PartialEq)]
struct Drag {
    card: Signal<Option<ProjectCard>>,
    target: Signal<Option<(String, usize)>>,
}

impl Drag {
    fn set_target(mut self, status_id: &str, place: usize) {
        let new = Some((status_id.to_string(), place));
        if self.card.peek().is_some() && *self.target.peek() != new {
            self.target.set(new);
        }
    }

    fn take_turn(mut self) -> Option<CardTurn> {
        let card = self.card.take()?;
        let (status_id, place) = self.target.take()?;
        Some(CardTurn {
            card_id: card.id,
            status_id,
            place,
        })
    }

    fn stop(mut self) {
        self.card.set(None);
        self.target.set(None);
    }

    fn find_line(self, status_id: &str, (card_id, place): (&str, usize)) -> &'static str {
        let target = self.target.read();
        let is_here = target
            .as_ref()
            .is_some_and(|(status, wanted)| status == status_id && *wanted == place);
        let card = self.card.read();
        let Some(card) = card.as_ref().filter(|card| is_here && card.id != card_id) else {
            return "";
        };
        let is_down =
            card.status_id == status_id && usize::try_from(card.place).is_ok_and(|old| old < place);
        if is_down {
            "shadow-[0_3px_0_0_var(--color-brand)]"
        } else {
            "shadow-[0_-3px_0_0_var(--color-brand)]"
        }
    }
}

#[component]
pub fn ShowColumns() -> Element {
    let desk = use_desk();
    let drag = Drag {
        card: desk.dragged,
        target: use_signal(|| None),
    };
    let statuses = desk.get_project().statuses;
    if !desk.has_match() {
        return rsx! { ShowNoMatch { class: "hidden lg:flex" } };
    }
    rsx! {
        div { class: "hidden h-[calc(100dvh-11.5rem)] min-h-96 gap-3 overflow-x-auto lg:flex",
            for status in statuses {
                ShowColumn { key: "{status.id}", status, drag }
            }
        }
    }
}

#[component]
fn ShowColumn(status: ProjectStatus, drag: Drag) -> Element {
    let desk = use_desk();
    let (cards, count) = desk.list_shown(&status.id);
    let text = if desk.build_view().filter.is_on() {
        format!("{} of {count}", cards.len())
    } else {
        count.to_string()
    };
    let id = status.id.clone();
    let over = move |event: DragEvent| {
        event.prevent_default();
        drag.set_target(&id, LAST_PLACE);
    };
    let drop = move |event: DragEvent| {
        event.prevent_default();
        if let Some(turn) = drag.take_turn() {
            desk.move_card(turn);
        }
    };
    rsx! {
        section { class: "flex min-h-0 min-w-44 flex-1 basis-0 flex-col gap-1 rounded-lg bg-muted/40 px-1 py-2", aria_label: "{status.name}", ondragover: over, ondrop: drop,
            h2 { class: "flex min-h-9 shrink-0 items-center gap-2 px-2 text-[0.9375rem] font-semibold text-foreground",
                ShowDot { color: status.color }
                span { class: "min-w-0 truncate", "{status.name}" }
                span { class: "font-normal text-muted-foreground", "{text}" }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto p-1",
                for (place, card) in cards {
                    ShowSmallCard { key: "{card.id}", card, place, drag }
                }
            }
        }
    }
}

#[component]
fn ShowSmallCard(card: ProjectCard, place: usize, drag: Drag) -> Element {
    let desk = use_desk();
    let mut dragged = drag.card;
    let project = desk.get_project();
    let line = drag.find_line(&card.status_id, (&card.id, place));
    let detail = format_card_line(&project, &card);
    let (id, status_id, own) = (card.id.clone(), card.status_id.clone(), card.clone());
    let start = move |event: DragEvent| {
        let _ = event.data_transfer().set_data("text/plain", &own.title);
        dragged.set(Some(own.clone()));
    };
    let over = move |event: DragEvent| {
        event.prevent_default();
        event.stop_propagation();
        drag.set_target(&status_id, place);
    };
    rsx! {
        div { class: "{CARD} {line}", draggable: true, ondragstart: start, ondragover: over, ondragend: move |_| drag.stop(),
            span { class: "flex w-full justify-between gap-2 text-[0.8125rem] leading-5 text-muted-foreground",
                "{format_number(&project, &card)}"
                if card.priority != CardPriority::None {
                    span { class: "{get_priority_look(card.priority)}", "{format_priority(card.priority)}" }
                }
            }
            button { r#type: "button", class: NAME, onclick: move |_| desk.open(DeskSheet::Card(id.clone())), "{card.title}" }
            if !detail.is_empty() {
                span { class: "text-sm leading-5 text-foreground/85", "{detail}" }
            }
            ShowCardEnd { card }
        }
    }
}

#[component]
fn ShowCardEnd(card: ProjectCard) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let labels = board.project.list_labels(&card);
    let mut people = board.people.iter();
    let person = people.find(|person| Some(&person.id) == card.person_id.as_ref());
    let has_family = format_family(&board, &card).is_some();
    if labels.is_empty() && person.is_none() && card.day.is_none() && !has_family {
        return rsx! {};
    }
    rsx! {
        span { class: "flex w-full items-end gap-2 pt-1",
            span { class: "flex min-w-0 flex-1 flex-wrap gap-x-3 gap-y-1",
                ShowFamily { card: card.clone(), class: "text-[0.8125rem] leading-5" }
                ShowCardDay { card: card.clone(), class: "text-[0.8125rem] leading-5" }
                for label in labels {
                    span { key: "{label.id}", class: "inline-flex min-w-0 items-center gap-2 text-[0.8125rem] font-medium leading-5 text-foreground/85",
                        ShowDot { color: label.color, class: "size-2" }
                        span { class: "truncate", "{label.name}" }
                    }
                }
            }
            if let Some(person) = person {
                ShowPersonMark { email: person.email.clone() }
            }
        }
    }
}
