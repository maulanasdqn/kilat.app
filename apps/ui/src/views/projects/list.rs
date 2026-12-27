use dioxus::prelude::*;

use crate::api::project_calls::list_projects;
use crate::api::project_types::ProjectRow;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::start::ShowProjectForm;
use crate::views::projects::words::format_open_sum;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

#[component]
pub fn ShowProjects() -> Element {
    let answer = use_api(list_projects);
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(rows)) if rows.is_empty() => rsx! { ShowProjectForm {} },
                Some(Ok(rows)) => rsx! { ShowProjectRows { rows } },
            }
        }
    }
}

#[component]
fn ShowProjectRows(rows: Vec<ProjectRow>) -> Element {
    let (old, open): (Vec<_>, Vec<_>) = rows.into_iter().partition(|row| row.archived_at.is_some());
    rsx! {
        h1 { tabindex: "-1", class: "{TITLE} outline-none", "Projects" }
        if !open.is_empty() {
            ShowRowList { rows: open }
        }
        Link { to: Route::NewProject {}, class: SECOND, "Start a project" }
        if !old.is_empty() {
            section { class: "flex flex-col gap-3",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "Archived" }
                ShowRowList { rows: old }
            }
        }
    }
}

#[component]
fn ShowRowList(rows: Vec<ProjectRow>) -> Element {
    rsx! {
        ul { class: "flex flex-col",
            for row in rows {
                li { key: "{row.id}", class: "border-b border-border", ShowProjectRow { row } }
            }
        }
    }
}

#[component]
fn ShowProjectRow(row: ProjectRow) -> Element {
    let sum = format_open_sum(
        row.template,
        (row.open_count, row.open_value),
        &row.currency,
    );
    rsx! {
        Link { to: Route::Project { id: row.id, filter: BoardFilter::default() }, class: "flex min-h-18 items-center gap-3 py-3 hover:bg-muted/60",
            span { class: "min-w-0 flex-1",
                span { class: "block text-[1.0625rem] font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{row.name}" }
                span { class: "block text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{sum}" }
            }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 text-muted-foreground" }
        }
    }
}
