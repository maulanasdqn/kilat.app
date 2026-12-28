use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::day_button::ShowCardDay;
use crate::views::projects::day_button::ShowPickDay;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::filter_parts::format_board_sum;
use crate::views::projects::filter_parts::ShowNoMatch;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::list_groups::use_open_groups;
use crate::views::projects::list_groups::ShowGroupHead;
use crate::views::projects::list_order::ListOrder;
use crate::views::projects::list_order::ListTeam;
use crate::views::projects::pick_sheet::PickOption;
use crate::views::projects::pick_sheet::ShowPickSheet;
use crate::views::projects::plan_time::find_plan_time;
use crate::views::projects::plan_time::PlanTime;
use crate::views::projects::smaller_words::format_family;
use crate::views::projects::words::format_value;
use crate::views::projects::words::get_card_words;
use crate::views::publish::MAIN;

const DAY_GROUPS: [(&str, &[PlanTime]); 4] = [
    ("Today", &[PlanTime::Late, PlanTime::Today]),
    ("This week", &[PlanTime::Week]),
    ("Later", &[PlanTime::Later]),
    ("No day yet", &[PlanTime::Empty]),
];

fn sort_by_day(desk: Desk, cards: Vec<ProjectCard>) -> Vec<ProjectCard> {
    let board = desk.board.read();
    let team = ListTeam {
        project: &board.project,
        people: &board.people,
    };
    ListOrder::default().sort_cards(cards, team)
}

#[component]
pub fn ShowPhoneList() -> Element {
    let desk = use_desk();
    let is_by_status = use_signal(|| false);
    let groups = use_open_groups();
    let project = desk.get_project();
    let first = project.statuses.first().map(|status| status.id.clone());
    let first = first.unwrap_or_default();
    let all = groups.list_groups(desk).into_iter();
    let (open, closed): (Vec<_>, Vec<_>) =
        all.partition(|group| group.status.status_type.is_open() && !is_by_status());
    let planned: Vec<ProjectCard> = open.into_iter().flat_map(|group| group.cards).collect();
    rsx! {
        div { class: "flex flex-1 flex-col gap-4 lg:hidden",
            ShowOrder { is_by_status }
            if !desk.has_match() {
                ShowNoMatch { class: "flex" }
            }
            ShowDayGroups { cards: sort_by_day(desk, planned) }
            if desk.has_match() {
                div { class: "flex flex-col gap-2",
                    for group in closed {
                        section { key: "{group.status.id}", aria_label: "{group.status.name}",
                            ShowGroupHead { group: group.clone(), groups }
                            if group.is_open {
                                ShowRows { cards: sort_by_day(desk, group.cards) }
                            }
                        }
                    }
                }
            }
            ShowActionBar { class: "mt-auto gap-3",
                ShowMainPart {
                    button { r#type: "button", class: MAIN, aria_keyshortcuts: "C", onclick: move |_| desk.open(DeskSheet::Add(first.clone())), "{get_card_words(project.template).add}" }
                }
            }
        }
    }
}

#[component]
fn ShowOrder(is_by_status: Signal<bool>) -> Element {
    let desk = use_desk();
    let mut is_open = use_signal(|| false);
    let name = get_plan_words(desk.get_project().template).name;
    let by_day = format!("By {}", name.to_lowercase());
    let names = [("day", by_day.clone()), ("status", "By status".to_string())];
    let options = names.map(|(id, label)| PickOption {
        id: id.to_string(),
        label,
        color: None,
    });
    let chosen = if is_by_status() { "status" } else { "day" };
    rsx! {
        div { class: "flex items-center justify-between gap-3 text-[0.9375rem]",
            p { class: "text-foreground/85", role: "status", {format_board_sum(desk)} }
            button { r#type: "button", class: "flex min-h-11 shrink-0 cursor-pointer items-center gap-1 font-semibold text-foreground", aria_haspopup: "dialog", onclick: move |_| is_open.set(true),
                if is_by_status() { "By status" } else { "{by_day}" }
                ShowIcon { name: IconName::ChevronRight, class: "size-4 rotate-90 text-muted-foreground" }
            }
        }
        if is_open() {
            ShowPickSheet { title: "Order of the list", options: options.to_vec(), chosen, on_close: move |()| is_open.set(false),
                on_choice: move |id: String| {
                    is_by_status.set(id == "status");
                    is_open.set(false);
                }
            }
        }
    }
}

#[component]
fn ShowDayGroups(cards: Vec<ProjectCard>) -> Element {
    let groups = DAY_GROUPS.into_iter().filter_map(|(name, times)| {
        let cards = cards.iter();
        let cards = cards.filter(|card| times.contains(&find_plan_time(card)));
        let cards: Vec<ProjectCard> = cards.cloned().collect();
        (!cards.is_empty()).then_some((name, cards))
    });
    rsx! {
        for (name, cards) in groups {
            section { key: "{name}", aria_label: name,
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{name}" }
                ShowRows { cards }
            }
        }
    }
}

#[component]
fn ShowRows(cards: Vec<ProjectCard>) -> Element {
    rsx! {
        ul {
            for card in cards {
                li { key: "{card.id}", class: "border-b border-border last:border-b-0", ShowPhoneRow { card } }
            }
        }
    }
}

#[component]
fn ShowPhoneRow(card: ProjectCard) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let status = project.find_status(&card.status_id).cloned();
    let value = card
        .value
        .map(|value| format_value(value, &project.currency));
    let name = status.as_ref().map(|status| status.name.clone());
    let family = format_family(&desk.board.read(), &card);
    let family = family.map(|text| {
        if card.main_id.is_some() {
            text
        } else {
            format!("{text} done")
        }
    });
    let line: Vec<String> = name.into_iter().chain(value).chain(family).collect();
    let id = card.id.clone();
    rsx! {
        div { class: "relative flex min-h-17 items-center gap-3 py-2",
            if let Some(status) = status {
                ShowDot { color: status.color }
            }
            div { class: "min-w-0 flex-1",
                button { r#type: "button", class: "block w-full cursor-pointer text-left text-base font-semibold text-foreground outline-none [overflow-wrap:anywhere] after:absolute after:inset-0 after:rounded focus-visible:after:ring-2 focus-visible:after:ring-ring", onclick: move |_| desk.open(DeskSheet::Card(id.clone())), "{card.title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", {line.join(", ")} }
            }
            if card.day.is_some() {
                ShowCardDay { card, class: "min-h-11 text-[0.9375rem]" }
            } else {
                ShowPickDay { card, class: "min-h-11 text-[0.9375rem] font-medium text-foreground/85" }
            }
        }
    }
}
