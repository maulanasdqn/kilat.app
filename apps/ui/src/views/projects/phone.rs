use dioxus::prelude::*;

use crate::api::project_types::CardPriority;
use crate::api::project_types::ProjectCard;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::projects::day_button::ShowCardDay;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::filter_parts::ShowNoMatch;
use crate::views::projects::label_words::ShowLabels;
use crate::views::projects::smaller_words::ShowFamily;
use crate::views::projects::words::format_phone_line;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::format_value;
use crate::views::projects::words::get_card_words;
use crate::views::projects::words::get_priority_look;
use crate::views::publish::MAIN;

fn find_first_tab(desk: Desk) -> String {
    let view = desk.build_view();
    let board = desk.board.peek();
    let statuses = &board.project.statuses;
    let has_cards = |id: &str| {
        let mut cards = board.cards.iter().filter(|card| card.status_id == id);
        cards.any(|card| view.has_card(card))
    };
    let found = statuses.iter().find(|status| has_cards(&status.id));
    let first = found.or(statuses.first());
    first.map(|status| status.id.clone()).unwrap_or_default()
}

fn use_tab(desk: Desk) -> Signal<String> {
    let mut selected = use_signal(|| find_first_tab(desk));
    let filter = use_memo(move || desk.build_view().filter);
    let mut old = use_signal(|| filter.peek().clone());
    use_effect(move || {
        let project = desk.get_project();
        let mut statuses = project.statuses.iter();
        if !statuses.any(|status| status.id == *selected.peek()) {
            selected.set(find_first_tab(desk));
        }
    });
    use_effect(move || {
        let new = filter();
        if *old.peek() != new {
            old.set(new);
            selected.set(find_first_tab(desk));
        }
    });
    selected
}

#[component]
pub fn ShowPhoneBoard() -> Element {
    let desk = use_desk();
    let selected = use_tab(desk);
    let board = desk.board.read();
    let words = get_card_words(board.project.template);
    let (cards, _) = desk.list_shown(&selected.read());
    let has_match = desk.has_match();
    rsx! {
        div { class: "flex flex-1 flex-col gap-4 lg:hidden",
            if has_match {
                ShowTabs { selected }
            } else {
                ShowNoMatch { class: "flex" }
            }
            if has_match && cards.is_empty() {
                p { class: "py-6 text-base text-muted-foreground", "Nothing here now" }
            }
            ul { class: "flex flex-col gap-3",
                for (_, card) in cards {
                    li { key: "{card.id}", ShowPhoneCard { card } }
                }
            }
            ShowActionBar { class: "mt-auto gap-3",
                ShowMainPart {
                    button { r#type: "button", class: MAIN, aria_keyshortcuts: "C", onclick: move |_| desk.open(DeskSheet::Add(selected())), "{words.add}" }
                }
            }
        }
    }
}

#[component]
fn ShowTabs(selected: Signal<String>) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let tabs = board.project.statuses.iter().map(|status| {
        let count = desk.list_shown(&status.id).0.len();
        (status.id.clone(), format!("{} {count}", status.name))
    });
    rsx! {
        div { class: "-mx-4 flex gap-2 overflow-x-auto px-4 py-1 sm:-mx-6 sm:px-6", role: "group", aria_label: "Status",
            for (id, label) in tabs {
                ShowTab { key: "{id}", id, label, selected }
            }
        }
    }
}

#[component]
fn ShowTab(id: String, label: String, selected: Signal<String>) -> Element {
    let is_selected = *selected.read() == id;
    let look = if is_selected {
        "border-primary bg-primary font-semibold text-primary-foreground"
    } else {
        "border-border font-medium text-foreground/85"
    };
    rsx! {
        button { r#type: "button", class: "flex h-11 shrink-0 cursor-pointer items-center rounded-lg border px-3 text-[0.9375rem] {look}", aria_pressed: is_selected, onclick: move |_| selected.set(id.clone()), "{label}" }
    }
}

#[component]
fn ShowPhoneCard(card: ProjectCard) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let line = format_phone_line(&project, &card);
    let labels = project.list_labels(&card);
    let (id, own) = (card.id.clone(), card.id.clone());
    rsx! {
        div { class: "relative flex flex-col gap-3 rounded-lg bg-muted p-4",
            div { class: "flex items-start gap-3",
                div { class: "min-w-0 flex-1",
                    button { r#type: "button", class: "block w-full cursor-pointer text-left text-[1.0625rem] font-semibold leading-6 text-foreground outline-none [overflow-wrap:anywhere] after:absolute after:inset-0 after:rounded-lg focus-visible:after:ring-2 focus-visible:after:ring-ring", onclick: move |_| desk.open(DeskSheet::Card(id.clone())), "{card.title}" }
                    p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{line}" }
                }
                if let Some(value) = card.value {
                    p { class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "{format_value(value, &project.currency)}" }
                }
            }
            div { class: "flex items-end gap-2",
                div { class: "flex min-w-0 flex-1 flex-wrap items-center gap-2",
                    ShowLabels { labels }
                    ShowFamily { card: card.clone(), class: "text-sm" }
                    ShowCardDay { card: card.clone(), class: "min-h-11 text-sm" }
                    if card.priority != CardPriority::None {
                        span { class: "text-sm {get_priority_look(card.priority)}", "{format_priority(card.priority)}" }
                    }
                }
                button { r#type: "button", class: "relative z-10 h-11 shrink-0 cursor-pointer rounded-lg border border-foreground/40 px-4 text-[0.9375rem] font-semibold text-foreground hover:bg-foreground/10", aria_label: "Move {card.title}", onclick: move |_| desk.open(DeskSheet::Move(own.clone())), "Move" }
            }
        }
    }
}
