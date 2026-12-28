use dioxus::prelude::*;

use crate::browser::move_to_field;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::filter::PersonFilter;
use crate::views::projects::filter_parts::format_board_sum;
use crate::views::projects::filter_parts::list_label_options;
use crate::views::projects::filter_parts::list_priority_options;
use crate::views::projects::filter_parts::list_time_options;
use crate::views::projects::filter_parts::FilterOption;
use crate::views::projects::filter_parts::ShowSearch;
use crate::views::projects::filter_parts::SEARCH_FIELD;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::view_switch::ShowViewSwitch;

const BUTTON: &str = "inline-flex h-11 shrink-0 cursor-pointer items-center gap-2 rounded-lg px-4 \
    text-[0.9375rem] font-semibold";

fn get_look(is_on: bool) -> &'static str {
    if is_on {
        "bg-primary text-primary-foreground hover:bg-primary/85"
    } else {
        "text-foreground/85 hover:bg-muted"
    }
}

#[component]
pub fn ShowFilterBar() -> Element {
    let desk = use_desk();
    let view = desk.build_view();
    let labels = list_label_options(desk, &view);
    let clear = move |_| {
        desk.set_filter(BoardFilter::default());
        move_to_field(SEARCH_FIELD);
    };
    rsx! {
        div { class: "hidden flex-wrap items-center gap-2 lg:flex",
            ShowSearch { id: SEARCH_FIELD, class: "h-11 w-70 text-[0.9375rem]" }
            ShowMine { person: view.filter.person }
            if !labels.is_empty() {
                ShowChoices { id: "filter-label", name: "Label", options: labels }
            }
            ShowChoices { id: "filter-priority", name: "Priority", options: list_priority_options(&view) }
            ShowChoices { id: "filter-day", name: get_plan_words(desk.get_project().template).name, options: list_time_options(&view) }
            if view.filter.is_on() {
                button { r#type: "button", class: "{BUTTON} text-foreground/85 underline", onclick: clear, "Clear" }
            }
            div { class: "flex min-w-fit flex-1 items-center justify-end gap-3",
                p { class: "text-[0.9375rem] text-foreground/85", role: "status", {format_board_sum(desk)} }
                ShowViewSwitch {}
            }
        }
    }
}

#[component]
fn ShowMine(person: PersonFilter) -> Element {
    let desk = use_desk();
    let is_on = person != PersonFilter::Everyone;
    let name = if person == PersonFilter::Nobody {
        "Nobody yet"
    } else {
        "Mine"
    };
    let next = if is_on {
        PersonFilter::Everyone
    } else {
        PersonFilter::Mine
    };
    rsx! {
        button { r#type: "button", class: "{BUTTON} {get_look(is_on)}", aria_pressed: is_on, onclick: move |_| desk.update_filter(|filter| filter.person = next), "{name}" }
    }
}

fn format_choices(name: &str, options: &[FilterOption]) -> String {
    let chosen: Vec<&FilterOption> = options.iter().filter(|option| option.is_on).collect();
    match chosen.as_slice() {
        [] => name.to_string(),
        [one] => format!("{name}: {}", one.name),
        more => format!("{name}: {}", more.len()),
    }
}

#[component]
fn ShowChoices(id: &'static str, name: &'static str, options: Vec<FilterOption>) -> Element {
    let mut is_open = use_signal(|| false);
    let text = format_choices(name, &options);
    let look = get_look(options.iter().any(|option| option.is_on));
    let on_key = move |event: KeyboardEvent| {
        if event.key() == Key::Escape && is_open() {
            is_open.set(false);
            move_to_field(id);
        }
    };
    rsx! {
        div { class: "relative", onkeydown: on_key,
            button { id, r#type: "button", class: "{BUTTON} {look}", aria_expanded: is_open(), onclick: move |_| is_open.toggle(),
                span { class: "max-w-48 truncate", "{text}" }
                ShowIcon { name: IconName::ChevronRight, class: "size-4 shrink-0 rotate-90" }
            }
            if is_open() {
                div { class: "fixed inset-0 z-30", onclick: move |_| is_open.set(false) }
                div { class: "motion-fade absolute left-0 top-full z-40 mt-2 max-h-96 w-60 overflow-y-auto rounded-lg border border-foreground/40 bg-card p-2 shadow-lg", role: "group", aria_label: name,
                    for option in options {
                        ShowChoice { key: "{option.name}", option }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowChoice(option: FilterOption) -> Element {
    let desk = use_desk();
    let value = option.value.clone();
    let look = if option.is_on {
        "bg-foreground/15 font-semibold text-foreground"
    } else {
        "font-medium text-foreground/85 hover:bg-muted"
    };
    rsx! {
        button { r#type: "button", class: "flex min-h-11 w-full cursor-pointer items-center gap-3 rounded-md px-3 text-left text-[0.9375rem] {look}", aria_pressed: option.is_on, onclick: move |_| desk.set_value(value.clone()),
            if let Some(color) = option.color {
                ShowDot { color }
            }
            span { class: "min-w-0 flex-1 truncate", "{option.name}" }
            if option.is_on {
                ShowIcon { name: IconName::Check, class: "size-4.5 shrink-0" }
            }
        }
    }
}
