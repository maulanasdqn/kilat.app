use dioxus::prelude::*;

use crate::api::project_types::CardPriority;
use crate::api::project_types::PartColor;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::filter::BoardView;
use crate::views::projects::filter::EMPTY_LABEL;
use crate::views::projects::plan_time::PlanTime;
use crate::views::projects::plan_time::FILTER_TIMES;
use crate::views::projects::words::format_open_sum;
use crate::views::projects::words::format_priority;
use crate::views::projects::words::format_shown_sum;
use crate::views::projects::words::get_card_words;
use crate::views::projects::words::PRIORITIES;
use crate::views::publish::SECOND;

pub const SEARCH_FIELD: &str = "board-search";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilterValue {
    Label(String),
    Priority(CardPriority),
    Time(PlanTime),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterOption {
    pub value: FilterValue,
    pub name: String,
    pub color: Option<PartColor>,
    pub is_on: bool,
}

impl Desk {
    pub fn update_filter(self, change: impl FnOnce(&mut BoardFilter)) {
        let mut filter = self.build_view().filter;
        change(&mut filter);
        self.set_filter(filter);
    }

    pub fn set_value(self, value: FilterValue) {
        self.update_filter(|filter| match value {
            FilterValue::Label(id) => filter.set_label(id),
            FilterValue::Priority(priority) => filter.set_priority(priority),
            FilterValue::Time(time) => filter.set_time(time),
        });
    }
}

pub fn list_label_options(desk: Desk, view: &BoardView) -> Vec<FilterOption> {
    let labels = desk.get_project().labels;
    if labels.is_empty() {
        return Vec::new();
    }
    let labels = labels.into_iter();
    let labels = labels.map(|label| (label.id, label.name, label.color));
    let empty = (
        EMPTY_LABEL.to_string(),
        "No label".to_string(),
        PartColor::Dark,
    );
    let options = labels.chain([empty]).map(|(id, name, color)| FilterOption {
        is_on: view.filter.label_ids.contains(&id),
        value: FilterValue::Label(id),
        name,
        color: Some(color),
    });
    options.collect()
}

pub fn list_priority_options(view: &BoardView) -> Vec<FilterOption> {
    let priorities = PRIORITIES.into_iter();
    let priorities = priorities.filter(|priority| *priority != CardPriority::None);
    let options = priorities.map(|priority| FilterOption {
        value: FilterValue::Priority(priority),
        name: format_priority(priority).to_string(),
        color: None,
        is_on: view.filter.priorities.contains(&priority),
    });
    options.collect()
}

pub fn list_time_options(view: &BoardView) -> Vec<FilterOption> {
    let options = FILTER_TIMES.into_iter().map(|time| FilterOption {
        value: FilterValue::Time(time),
        name: time.get_name().to_string(),
        color: None,
        is_on: view.filter.times.contains(&time),
    });
    options.collect()
}

pub fn format_board_sum(desk: Desk) -> String {
    let view = desk.build_view();
    let board = desk.board.read();
    let project = &board.project;
    if !view.filter.is_on() {
        return format_open_sum(project.template, board.count_open(), &project.currency);
    }
    let (shown, value) = view.count_shown(&board.cards);
    let sum = (shown, value, board.cards.len());
    format_shown_sum(project.template, sum, &project.currency)
}

#[component]
pub fn ShowSearch(id: &'static str, class: &'static str) -> Element {
    let desk = use_desk();
    let words = get_card_words(desk.get_project().template);
    let label = format!("Search {}", words.more);
    let search = desk.build_view().filter.search;
    rsx! {
        label { class: "flex items-center gap-2 rounded-lg border border-muted-foreground/75 px-3 focus-within:border-primary {class}",
            ShowIcon { name: IconName::Search, class: "size-4.5 shrink-0 text-muted-foreground" }
            input { id, class: "w-full min-w-0 bg-transparent text-foreground outline-none placeholder:text-muted-foreground", r#type: "search", autocomplete: "off", aria_label: "{label}", placeholder: "{label}", maxlength: 100, value: "{search}", oninput: move |event| desk.update_filter(|filter| filter.search = event.value()) }
        }
    }
}

#[component]
pub fn ShowNoMatch(class: &'static str) -> Element {
    let desk = use_desk();
    let words = get_card_words(desk.get_project().template);
    rsx! {
        div { class: "flex-col items-start gap-4 py-6 {class}", role: "status",
            p { class: "text-base text-foreground", "No {words.one} matches" }
            button { r#type: "button", class: "{SECOND} sm:w-auto sm:px-6", onclick: move |_| desk.set_filter(BoardFilter::default()), "Clear the filter" }
        }
    }
}
