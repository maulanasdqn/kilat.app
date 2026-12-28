use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::projects::card_head::LINK;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::filter::PersonFilter;
use crate::views::projects::filter_parts::list_label_options;
use crate::views::projects::filter_parts::list_priority_options;
use crate::views::projects::filter_parts::list_time_options;
use crate::views::projects::filter_parts::FilterOption;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::words::format_card_count;
use crate::views::publish::MAIN;

const PEOPLE: [(PersonFilter, &str); 3] = [
    (PersonFilter::Everyone, "Everyone"),
    (PersonFilter::Mine, "Mine"),
    (PersonFilter::Nobody, "Nobody yet"),
];

#[component]
pub fn ShowFilterPage() -> Element {
    let desk = use_desk();
    let view = desk.build_view();
    let project = desk.get_project();
    let (count, _) = view.count_shown(&desk.board.read().cards);
    let labels = list_label_options(desk, &view);
    rsx! {
        ShowSheet { label: "Filter", place: SheetPlace::Page, on_close: move |()| desk.close(),
            div { class: "flex shrink-0 items-center justify-between gap-3 px-5 pt-3",
                button { r#type: "button", class: "{LINK} min-w-0 gap-2 text-base", onclick: move |_| desk.close(),
                    ShowIcon { name: IconName::ArrowLeft }
                    span { class: "truncate", "{project.name}" }
                }
                if view.filter.is_on() {
                    button { r#type: "button", class: "{LINK} shrink-0", onclick: move |_| desk.set_filter(BoardFilter::default()), "Clear" }
                }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-6 pt-4",
                h2 { class: "text-3xl font-bold leading-10 tracking-tight text-foreground", "Filter" }
                ShowPeople { person: view.filter.person }
                if !labels.is_empty() {
                    ShowGroup { name: "Label", options: labels }
                }
                ShowGroup { name: "Priority", options: list_priority_options(&view) }
                ShowGroup { name: get_plan_words(project.template).name, options: list_time_options(&view) }
            }
            div { class: "shrink-0 border-t border-border px-5 py-3",
                button { r#type: "button", class: MAIN, onclick: move |_| desk.close(), "Show {format_card_count(project.template, count)}" }
            }
        }
    }
}

#[component]
fn ShowPeople(person: PersonFilter) -> Element {
    let desk = use_desk();
    rsx! {
        ShowChips { name: "Person",
            for (choice, name) in PEOPLE {
                ShowChip { key: "{name}", is_on: person == choice, on_tap: move |()| desk.update_filter(|filter| filter.person = choice), "{name}" }
            }
        }
    }
}

#[component]
fn ShowGroup(name: &'static str, options: Vec<FilterOption>) -> Element {
    let desk = use_desk();
    rsx! {
        ShowChips { name,
            for option in options {
                ShowChip { key: "{option.name}", is_on: option.is_on, on_tap: move |()| desk.set_value(option.value.clone()),
                    if let Some(color) = option.color {
                        ShowDot { color }
                    }
                    span { class: "truncate", "{option.name}" }
                }
            }
        }
    }
}

#[component]
fn ShowChips(name: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3", role: "group", aria_label: name,
            h3 { class: "text-[1.0625rem] font-semibold leading-6 text-foreground", "{name}" }
            div { class: "flex flex-wrap gap-2", {children} }
        }
    }
}

#[component]
fn ShowChip(is_on: bool, on_tap: EventHandler<()>, children: Element) -> Element {
    let look = if is_on {
        "border-primary bg-primary text-primary-foreground"
    } else {
        "border-foreground/40 text-foreground"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex h-11 max-w-full cursor-pointer items-center gap-2 rounded-lg border px-4 text-[0.9375rem] font-semibold {look}", aria_pressed: is_on, onclick: move |_| on_tap.call(()), {children} }
    }
}
