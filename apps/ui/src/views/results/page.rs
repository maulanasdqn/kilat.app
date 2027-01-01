use dioxus::prelude::*;

use crate::api::early::use_is_loading;
use crate::api::early::use_zone_start;
use crate::api::public_settings::use_public_settings;
use crate::api::result_types::load_results;
use crate::api::result_types::ResultPage;
use crate::api::session::use_api;
use crate::layout::ShowAccountButton;
use crate::route::Route;
use crate::views::create::writer_closed::ShowWriterClosed;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::ListControls;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::results::lesson::ShowLesson;
use crate::views::results::no_results::ShowNoResults;
use crate::views::results::result_rows::ShowResultRow;
use crate::views::results::result_sums::ShowResultSums;
use crate::views::results::result_table::ShowResultTable;

const CHUNK: i64 = 20;
const PERIODS: [(&str, &str); 3] = [
    ("7", "Last 7 days"),
    ("30", "Last 30 days"),
    ("90", "Last 90 days"),
];
const SORTS: [(&str, &str); 2] = [("sort=newest", "Newest"), ("sort=views", "Most views")];
const START: ListStart = ListStart {
    view: "30",
    extra: "sort=newest",
    build_route: |list| Route::Results { list },
};
const CHOICE: &str = "h-11 min-w-0 cursor-pointer rounded-lg bg-background text-[0.9375rem] \
    font-semibold text-foreground";

fn format_path((days, sort): (&str, &str), page: i64) -> String {
    let max = page * CHUNK;
    format!("/results?days={days}&{sort}&max={max}")
}

pub fn build_first_path(list: &ListQuery) -> String {
    let choice = (START.read_view(list), START.read_extra(list));
    format_path((&choice.0, &choice.1), list.page.unwrap_or(1))
}

fn build_path(controls: &ListControls) -> String {
    let choice = ((controls.source)(), (controls.extra)());
    format_path((&choice.0, &choice.1), (controls.page)())
}

#[component]
pub fn ShowResults(list: ListQuery) -> Element {
    if !use_public_settings().is_writer_open {
        return rsx! { ShowWriterClosed { title: "Results" } };
    }
    rsx! { ShowOpenResults { list } }
}

#[component]
fn ShowOpenResults(list: ListQuery) -> Element {
    let controls = use_address_controls(&list, START);
    let found = use_api(move || load_results(build_path(&controls)));
    use_zone_start(found, || build_first_path(&list));
    let is_loading = use_is_loading(found);
    let has_posts = matches!(&*found.read(), Some(Ok(page)) if page.has_posts);
    rsx! {
        div { class: "mx-auto flex w-full max-w-5xl flex-col gap-7",
            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                div { class: "flex w-full items-center justify-between gap-4 lg:w-auto",
                    h1 { class: TITLE, "Results" }
                    ShowAccountButton {}
                }
                if has_posts {
                    ShowChoice { label: "Period", look: "border border-foreground/40 px-3", options: &PERIODS, value: (controls.source)(), on_change: move |days| controls.set_view(days) }
                }
            }
            match &*found.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(page)) => rsx! { ShowResultList { page: page.clone(), controls, is_loading } },
            }
        }
    }
}

#[component]
fn ShowChoice(
    label: &'static str,
    look: &'static str,
    options: &'static [(&'static str, &'static str)],
    value: String,
    on_change: EventHandler<String>,
) -> Element {
    rsx! {
        select { class: "{CHOICE} {look}", aria_label: label, onchange: move |event| on_change.call(event.value()),
            for (key , name) in options.iter().copied() {
                option { key: "{key}", value: key, selected: key == value, "{name}" }
            }
        }
    }
}

#[component]
fn ShowResultList(page: ResultPage, controls: ListControls, is_loading: bool) -> Element {
    if page.rows.is_empty() {
        return rsx! { ShowNoResults { page } };
    }
    let title = match page.count {
        1 => "Your post".to_string(),
        count => format!("Your {count} posts"),
    };
    let mut next = controls.page;
    rsx! {
        if page.sums.views.count.is_some() {
            ShowResultSums { sums: page.sums }
        }
        if let Some(lesson) = page.lesson {
            ShowLesson { lesson }
        }
        section { class: "flex flex-col gap-3",
            div { class: "flex min-h-11 items-center justify-between gap-4",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                ShowChoice { label: "Show first", look: "text-right", options: &SORTS, value: (controls.extra)(), on_change: move |sort| controls.set_extra(sort) }
            }
            div { class: "divide-y divide-border border-t border-border lg:hidden",
                for row in page.rows.clone() {
                    ShowResultRow { key: "{row.post_id}{row.turn}", row }
                }
            }
            ShowResultTable { rows: page.rows }
        }
        if page.has_more && is_loading {
            button { r#type: "button", class: SECOND, disabled: true, "More posts load…" }
        } else if page.has_more {
            button { r#type: "button", class: SECOND, onclick: move |_| next += 1,
                onvisible: move |event| if event.is_intersecting().unwrap_or(false) { next += 1 },
                "Show more posts"
            }
        }
    }
}
