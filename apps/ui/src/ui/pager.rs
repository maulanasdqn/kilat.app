use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::page_counts::PageCounts;
use crate::api::types::Page;
use crate::api::types::Pagination;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const FIRST_PAGE: i64 = 1;
const END_ROW: &str = "relative flex min-h-11 items-center justify-center gap-2 border-t \
    border-border py-3 text-[0.9375rem] tabular-nums text-muted-foreground";
const LOAD_AHEAD: &str = "pointer-events-none absolute bottom-0 left-0 h-[150vh] w-px";
const TOTAL_LINE: &str = "text-[0.9375rem] tabular-nums text-muted-foreground";
const ONE_ROW: i64 = 1;

pub fn has_next_page(details: &Pagination) -> bool {
    details.page_number() < details.page_count()
}

pub fn build_end_text(details: &Pagination, noun: &str) -> String {
    let total = details.total_count();
    if total == 0 {
        return format!("No {noun}");
    }
    let page = details.page_number();
    let shown = (page * details.page_size()).min(total);
    if shown < total {
        return format!("{shown} of {total} {noun}");
    }
    if page == FIRST_PAGE {
        return format!("{total} {noun}");
    }
    format!("All {total} {noun}")
}

pub fn build_total_text(details: &Pagination, noun: &str) -> String {
    let total = details.total_count();
    if total == ONE_ROW {
        let one = noun.strip_suffix('s').unwrap_or(noun);
        return format!("{total} {one}");
    }
    format!("{total} {noun}")
}

pub fn find_list_total<T>(answer: Option<&Result<Page<T>, ApiError>>) -> Option<Pagination> {
    match answer {
        Some(Ok(page)) if !page.data.is_empty() => Some(page.meta.clone()),
        _ => None,
    }
}

#[component]
pub fn ShowListTotal(pagination: Pagination, noun: &'static str) -> Element {
    rsx! {
        p { class: TOTAL_LINE, "{build_total_text(&pagination, noun)}" }
    }
}

#[component]
pub fn ShowPager(
    pagination: Pagination,
    noun: &'static str,
    is_loading: bool,
    on_change: EventHandler<i64>,
) -> Element {
    let next = pagination.page_number() + 1;
    rsx! {
        ShowPageEnd {
            text: build_end_text(&pagination, noun),
            is_loading,
            has_next: has_next_page(&pagination),
            on_next: move |()| on_change.call(next),
        }
    }
}

#[component]
pub fn ShowPageEnd(
    text: String,
    is_loading: bool,
    has_next: bool,
    on_next: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: END_ROW, role: "status", aria_live: "polite",
            if is_loading {
                ShowIcon { name: IconName::Loader, class: "size-4 animate-spin" }
            } else if has_next {
                div { class: LOAD_AHEAD, aria_hidden: "true",
                    onvisible: move |event| if event.is_intersecting().unwrap_or(false) { on_next.call(()) },
                }
            }
            "{text}"
        }
    }
}

#[cfg(test)]
#[path = "pager_tests.rs"]
mod tests;
