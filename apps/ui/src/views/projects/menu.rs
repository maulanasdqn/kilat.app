use dioxus::prelude::*;

use crate::api::project_calls::list_projects;
use crate::api::project_calls::move_project;
use crate::api::project_calls::rename_project;
use crate::api::project_types::ProjectRow;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::card_sheets::ShowLineField;
use crate::views::projects::desk::use_desk;
use crate::views::projects::filter::BoardFilter;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const CLOSE_MILLIS: u32 = 250;
const LINK: &str = "flex min-h-13 w-full cursor-pointer items-center border-b border-border py-2 \
    text-left text-base font-semibold text-foreground hover:bg-muted/60 [overflow-wrap:anywhere]";

#[component]
pub fn ShowProjectMenu() -> Element {
    let (desk, attempt) = (use_desk(), use_attempt());
    let project = desk.get_project();
    let name = use_signal(|| project.name.clone());
    let on_close = move |()| desk.close();
    let id = project.id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let id = id.clone();
        attempt.start(async move {
            desk.save_project(rename_project(&id, &name()).await?);
            desk.close();
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: "This project", place: SheetPlace::Front, on_close,
            ShowSheetHead { title: "This project", on_close }
            form { class: "flex flex-col gap-4", onsubmit: save,
                ShowLineField { id: "project-new-name", label: "Name", value: name }
                ShowProblemBox { attempt }
                button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Save the name" }
            }
            ShowArchive { attempt }
            ShowOtherProjects { own_id: project.id }
        }
    }
}

#[component]
fn ShowArchive(attempt: Attempt) -> Element {
    let (desk, toasts) = (use_desk(), use_toasts());
    let project = desk.get_project();
    let is_archived = project.archived_at.is_some();
    let archive = move |_| {
        let id = project.id.clone();
        let name = project.name.clone();
        attempt.start(async move {
            let project = move_project(&id, !is_archived).await?;
            let words = if is_archived {
                "is back in your projects"
            } else {
                "is in the archive"
            };
            toasts.show(IconName::CircleCheck, format!("{name} {words}"));
            desk.save_project(project);
            desk.close();
            Ok(())
        });
    };
    rsx! {
        button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: archive, if is_archived { "Take it out of the archive" } else { "Archive this project" } }
    }
}

#[component]
fn ShowOtherProjects(own_id: String) -> Element {
    let desk = use_desk();
    let answer = use_api(list_projects);
    let rows = answer
        .read()
        .clone()
        .and_then(Result::ok)
        .unwrap_or_default();
    let is_other = |row: &ProjectRow| row.id != own_id && row.archived_at.is_none();
    let rows: Vec<ProjectRow> = rows.into_iter().filter(is_other).collect();
    if rows.is_empty() {
        return rsx! {};
    }
    let pages = navigator();
    let open = use_callback(move |id: String| {
        desk.close();
        dioxus::core::spawn_forever(async move {
            wait_for_millis(CLOSE_MILLIS).await;
            pages.push(Route::Project {
                id,
                filter: BoardFilter::default(),
            });
        });
    });
    rsx! {
        section { class: "flex flex-col gap-1",
            h3 { class: "text-lg font-bold leading-7 text-foreground", "Other projects" }
            for row in rows {
                button { key: "{row.id}", r#type: "button", class: LINK, onclick: move |_| open.call(row.id.clone()), "{row.name}" }
            }
        }
    }
}
