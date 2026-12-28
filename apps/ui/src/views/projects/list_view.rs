use dioxus::prelude::*;

use crate::api::project_types::ProjectTemplate;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::filter_parts::ShowNoMatch;
use crate::views::projects::list_groups::use_open_groups;
use crate::views::projects::list_groups::OpenGroups;
use crate::views::projects::list_groups::ShowGroupHead;
use crate::views::projects::list_groups::StatusGroup;
use crate::views::projects::list_order::ListColumn;
use crate::views::projects::list_order::ListOrder;
use crate::views::projects::list_order::ListTeam;
use crate::views::projects::list_row::ShowListRow;

pub const NUMBER: &str = "w-16 shrink-0";
pub const NAME: &str = "min-w-0 flex-1";
pub const LABEL: &str = "w-28 shrink-0";
pub const PRIORITY: &str = "w-20 shrink-0";
pub const VALUE: &str = "w-24 shrink-0 text-right";
pub const DAY: &str = "w-40 shrink-0 pl-6";
pub const PERSON: &str = "w-14 shrink-0";

#[component]
pub fn ShowComputerList() -> Element {
    let desk = use_desk();
    let order = use_signal(ListOrder::default);
    let groups = use_open_groups();
    if !desk.has_match() {
        return rsx! { ShowNoMatch { class: "hidden lg:flex" } };
    }
    let list = groups.list_groups(desk).into_iter();
    let (open, closed): (Vec<StatusGroup>, Vec<StatusGroup>) =
        list.partition(|group| group.status.status_type.is_open());
    rsx! {
        div { class: "hidden flex-col gap-1 lg:flex",
            ShowListHead { order }
            for group in open {
                ShowListGroup { key: "{group.status.id}", group, groups, order }
            }
            div { class: "flex flex-wrap gap-x-3",
                for group in closed {
                    ShowListGroup { key: "{group.status.id}", group, groups, order }
                }
            }
        }
    }
}

#[component]
fn ShowListHead(order: Signal<ListOrder>) -> Element {
    let desk = use_desk();
    let template = desk.get_project().template;
    let is_sales = template == ProjectTemplate::Sales;
    let title = if is_sales { "Company" } else { "Issue" };
    let day = get_plan_words(template).name;
    rsx! {
        div { class: "sticky top-0 z-20 flex h-9 items-center gap-4 bg-background px-3 text-[0.8125rem] leading-[1.125rem]", role: "group", aria_label: "Sort by",
            ShowColumnName { class: NUMBER, column: ListColumn::Number, name: "Number", order }
            ShowColumnName { class: NAME, column: ListColumn::Title, name: title, order }
            ShowColumnName { class: LABEL, column: ListColumn::Label, name: "Label", order }
            ShowColumnName { class: PRIORITY, column: ListColumn::Priority, name: "Priority", order }
            if is_sales {
                ShowColumnName { class: VALUE, column: ListColumn::Value, name: "Value", order }
            }
            ShowColumnName { class: DAY, column: ListColumn::Day, name: day, order }
            ShowColumnName { class: PERSON, column: ListColumn::Person, name: "Person", order }
        }
    }
}

#[component]
fn ShowColumnName(
    class: &'static str,
    column: ListColumn,
    name: &'static str,
    order: Signal<ListOrder>,
) -> Element {
    let now = order();
    let is_on = now.column == column;
    let look = if is_on {
        "font-semibold text-foreground"
    } else {
        "font-medium text-muted-foreground"
    };
    let turn = if now.is_down {
        "rotate-90"
    } else {
        "-rotate-90"
    };
    rsx! {
        div { class,
            button { r#type: "button", class: "inline-flex h-9 cursor-pointer items-center gap-1 whitespace-nowrap hover:text-foreground {look}", aria_pressed: is_on, onclick: move |_| order.set(now.build_next(column)),
                "{name}"
                if is_on {
                    ShowIcon { name: IconName::ArrowRight, class: "size-3.5 shrink-0 {turn}" }
                    span { class: "sr-only", if now.is_down { ", from high to low" } else { ", from low to high" } }
                }
            }
        }
    }
}

#[component]
fn ShowListGroup(group: StatusGroup, groups: OpenGroups, order: Signal<ListOrder>) -> Element {
    let desk = use_desk();
    let width = if group.is_open || group.status.status_type.is_open() {
        "w-full"
    } else {
        "min-w-60 flex-1"
    };
    let mut cards = group.cards.clone();
    if group.is_open {
        let board = desk.board.read();
        let team = ListTeam {
            project: &board.project,
            people: &board.people,
        };
        cards = order().sort_cards(cards, team);
    }
    let is_open = group.is_open;
    rsx! {
        section { class: "relative {width}", aria_label: "{group.status.name}",
            ShowGroupHead { group: group.clone(), groups }
            if is_open {
                ul {
                    for card in cards {
                        li { key: "{card.id}", class: "border-b border-border/60 last:border-b-0", ShowListRow { card } }
                    }
                }
            }
        }
    }
}
