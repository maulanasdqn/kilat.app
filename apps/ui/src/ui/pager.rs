use dioxus::prelude::*;

use crate::api::page_counts::PageCounts;
use crate::api::types::Pagination;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const FIRST_PAGE: i64 = 1;
const NEIGHBOR_SPAN: i64 = 1;
const SKIPPED_ONE: i64 = 2;
const PHONE_SLOTS: usize = 5;
const PAGE_BUTTON: &str = "h-11 min-w-11 place-items-center rounded-md px-2 text-[0.9375rem] font-medium tabular-nums transition-all duration-200 active:scale-95";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PageSlot {
    Number(i64),
    Gap,
}

pub fn build_page_slots(current: i64, last: i64) -> Vec<PageSlot> {
    let mut slots = Vec::new();
    let mut previous = 0;
    for page in FIRST_PAGE..=last {
        let is_edge = page == FIRST_PAGE || page == last;
        let is_near = (page - current).abs() <= NEIGHBOR_SPAN;
        if !is_edge && !is_near {
            continue;
        }
        if page - previous == SKIPPED_ONE {
            slots.push(PageSlot::Number(previous + 1));
        } else if page - previous > SKIPPED_ONE {
            slots.push(PageSlot::Gap);
        }
        slots.push(PageSlot::Number(page));
        previous = page;
    }
    slots
}

pub fn build_range_text(details: &Pagination, noun: &str) -> String {
    let total = details.total_count();
    if total == 0 {
        return format!("No {noun}");
    }
    let page = details.page_number();
    let size = details.page_size();
    let first = (page - 1) * size + 1;
    let last = (page * size).min(total);
    format!("{first}–{last} of {total} {noun}")
}

#[component]
pub fn ShowPager(
    pagination: Pagination,
    noun: &'static str,
    on_change: EventHandler<i64>,
) -> Element {
    let current = pagination.page_number();
    let last = pagination.page_count().max(FIRST_PAGE);
    let slots = build_page_slots(current, last);
    let has_many = slots.len() > PHONE_SLOTS;
    rsx! {
        div { class: "flex flex-col items-center justify-between gap-3 border-t border-border py-3 sm:flex-row",
            span { class: "text-[0.9375rem] tabular-nums text-muted-foreground", "{build_range_text(&pagination, noun)}" }
            nav { class: if last == FIRST_PAGE { "hidden" } else { "flex flex-wrap items-center justify-center gap-1" }, aria_label: "Pages",
                ShowStepButton { icon: IconName::ChevronLeft, label: "Previous page", is_enabled: current > FIRST_PAGE, on_click: move |()| on_change.call(current - 1) }
                for (position, slot) in slots.into_iter().enumerate() {
                    match slot {
                        PageSlot::Gap => rsx! { span { key: "gap-{position}", class: "px-1 text-[0.9375rem] text-muted-foreground", "…" } },
                        PageSlot::Number(page) => rsx! { ShowPageButton { key: "{page}", page, is_current: page == current, is_extra: has_many && page != FIRST_PAGE && page != last, on_change } },
                    }
                }
                ShowStepButton { icon: IconName::ChevronRight, label: "Next page", is_enabled: current < last, on_click: move |()| on_change.call(current + 1) }
            }
        }
    }
}

#[component]
fn ShowPageButton(
    page: i64,
    is_current: bool,
    is_extra: bool,
    on_change: EventHandler<i64>,
) -> Element {
    let place = if is_extra && !is_current {
        "hidden sm:grid"
    } else {
        "grid"
    };
    let state = if is_current {
        "bg-primary text-primary-foreground"
    } else {
        "text-muted-foreground hover:bg-muted hover:text-foreground"
    };
    rsx! {
        button {
            r#type: "button",
            class: "{place} {PAGE_BUTTON} {state}",
            aria_current: if is_current { "page" } else { "false" },
            onclick: move |_| if !is_current { on_change.call(page) },
            "{page}"
        }
    }
}

#[component]
fn ShowStepButton(
    icon: IconName,
    label: &'static str,
    is_enabled: bool,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "grid {PAGE_BUTTON} border border-border text-muted-foreground hover:bg-muted hover:text-foreground",
            title: label,
            aria_label: label,
            disabled: !is_enabled,
            onclick: move |_| on_click.call(()),
            ShowIcon { name: icon, class: "size-3.5" }
        }
    }
}

#[cfg(test)]
#[path = "pager_tests.rs"]
mod tests;
