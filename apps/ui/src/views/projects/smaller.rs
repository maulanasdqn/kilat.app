use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::api::smaller_cards::SmallerSum;
use crate::api::smaller_cards::MOST_SMALLER;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::card_head::BACK;
use crate::views::projects::day_words::find_day_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::person_mark::ShowPersonMark;
use crate::views::projects::smaller_form::ShowSmallerForm;
use crate::views::waiting::move_focus_later;

const TITLE: &str = "block w-full cursor-pointer text-left text-base leading-6 outline-none \
    [overflow-wrap:anywhere] after:absolute after:inset-0 after:rounded \
    focus-visible:after:ring-2 focus-visible:after:ring-ring";
const CIRCLE: &str = "grid size-6 place-items-center rounded-full";

#[component]
pub fn ShowSmaller(card: ProjectCard) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let is_smaller = board.find_main(&card).is_some();
    if is_smaller || board.project.template == ProjectTemplate::Sales {
        return rsx! {};
    }
    let cards = board.list_smaller(&card.id);
    let is_full = cards.len() >= MOST_SMALLER;
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "Smaller issues",
            ShowSmallerHead { sum: board.count_smaller(&card.id) }
            div {
                if !cards.is_empty() {
                    ul {
                        for card in cards {
                            li { key: "{card.id}", class: "border-b border-border", ShowSmallerRow { card } }
                        }
                    }
                }
                if is_full {
                    p { class: "py-3 text-[0.9375rem] text-muted-foreground", "An issue has up to {MOST_SMALLER} smaller issues" }
                } else {
                    ShowSmallerForm { main_id: card.id.clone() }
                }
            }
        }
    }
}

#[component]
fn ShowSmallerHead(sum: Option<SmallerSum>) -> Element {
    let width = sum.map(|sum| sum.done * 100 / sum.all.max(1));
    rsx! {
        div { class: "flex items-baseline justify-between gap-3",
            h3 { class: "text-xl font-bold leading-7 text-foreground", "Smaller issues" }
            p { class: "text-[0.9375rem] text-foreground/85", role: "status",
                if let Some(sum) = sum { "{sum.done} of {sum.all} done" }
            }
        }
        if let Some(width) = width {
            div { class: "h-1.5 overflow-hidden rounded-full bg-foreground/20", aria_hidden: true,
                div { class: "h-full rounded-full bg-[#6fc08f]", style: "width: {width}%" }
            }
        }
    }
}

#[component]
fn ShowSmallerRow(card: ProjectCard) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let is_open = board.is_open(&card);
    let look = if is_open {
        "font-semibold text-foreground"
    } else {
        "text-muted-foreground line-through"
    };
    let day = find_day_words(&board.project, &card).filter(|_| is_open);
    let mut people = board.people.iter();
    let person = people.find(|person| Some(&person.id) == card.person_id.as_ref());
    let person = person.map(|person| person.email.clone());
    let id = card.id.clone();
    let open = move |_| {
        desk.open(DeskSheet::Card(id.clone()));
        move_focus_later(BACK);
    };
    rsx! {
        div { class: "relative flex min-h-12 items-center gap-1 py-1 hover:bg-muted/60",
            ShowCircle { card: card.clone(), is_open }
            div { class: "min-w-0 flex-1 py-1",
                button { r#type: "button", class: "{TITLE} {look}", onclick: open, "{card.title}" }
                if let Some(day) = day {
                    p { class: "text-[0.9375rem] leading-5 {day.turn.get_look()}", "{day.text}" }
                }
            }
            if let Some(email) = person {
                ShowPersonMark { email }
            }
        }
    }
}

#[component]
fn ShowCircle(card: ProjectCard, is_open: bool) -> Element {
    let desk = use_desk();
    let look = if is_open {
        "border-2 border-muted-foreground"
    } else {
        "bg-[#6fc08f] text-black"
    };
    let label = format!("{} is done", card.title);
    let turn = move |_| {
        let turn = desk.board.peek().find_circle_turn(&card);
        if let Some(turn) = turn {
            desk.move_card(turn);
        }
    };
    rsx! {
        button { r#type: "button", class: "relative z-10 -ml-2.5 grid size-11 shrink-0 cursor-pointer place-items-center rounded-full", role: "checkbox", aria_checked: !is_open, aria_label: label, onclick: turn,
            span { class: "{CIRCLE} {look}",
                if !is_open {
                    ShowIcon { name: IconName::Check, class: "size-3.5" }
                }
            }
        }
    }
}
