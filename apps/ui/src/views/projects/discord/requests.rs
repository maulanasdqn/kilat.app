use dioxus::prelude::*;

use crate::api::discord_calls::load_discord;
use crate::api::discord_calls::DiscordRequest;
use crate::api::discord_calls::DiscordView;
use crate::api::project_calls::list_projects;
use crate::api::session::use_api;
use crate::browser::wait_for_return;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::discord::disconnect::ShowDisconnect;
use crate::views::projects::discord::request_card::ShowRequestCard;
use crate::views::projects::discord::steps::ShowStart;
use crate::views::projects::discord::steps::ShowSteps;
use crate::views::projects::discord::words::format_title;
use crate::views::projects::filter::BoardFilter;
use crate::views::publish::TITLE;

pub const LIST_TITLE: &str = "discord-title";
const LINE: &str = "text-base leading-6 text-muted-foreground";

#[component]
pub fn ShowRequests(id: String) -> Element {
    let mut version = use_signal(|| 0);
    let answer = use_api(move || {
        version();
        load_discord()
    });
    let projects = use_api(list_projects);
    use_future(move || async move {
        loop {
            wait_for_return().await;
            version += 1;
        }
    });
    let rows = projects.read().clone().and_then(Result::ok);
    let rows = rows.unwrap_or_default();
    let project = rows.into_iter().find(|row| row.id == id);
    let name = project.map_or_else(|| "Sales".to_string(), |row| row.name);
    let found = answer.read().clone();
    let back = Route::Project {
        id: id.clone(),
        filter: BoardFilter::default(),
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: back, label: name }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(view)) if !view.is_open => rsx! {
                    h1 { class: TITLE, "Discord is not open yet" }
                },
                Some(Ok(view)) if view.is_connected => rsx! { ShowList { project_id: id, view, version } },
                Some(Ok(_)) => rsx! { ShowStart { project_id: id } },
            }
        }
    }
}

fn find_first_open(requests: &[DiscordRequest]) -> Option<String> {
    let first = requests.iter().find(|row| row.answered_at.is_none());
    first.map(|row| row.id.clone())
}

#[component]
fn ShowList(project_id: String, view: DiscordView, version: Signal<u32>) -> Element {
    let first = find_first_open(&view.requests);
    let days = view.kept_days;
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { id: LIST_TITLE, tabindex: "-1", class: "{TITLE} outline-none", "{format_title(&view.requests)}" }
            p { class: LINE,
                if view.requests.is_empty() {
                    "Save a message in Discord, and it shows here. kilat deletes the words after {days} days"
                } else {
                    "You saved them in Discord. kilat deletes the words after {days} days"
                }
            }
        }
        if view.requests.is_empty() {
            ShowSteps {}
        }
        ul { class: "flex flex-col gap-4",
            for request in view.requests {
                li { key: "{request.id}",
                    ShowRequestCard { is_first: first.as_deref() == Some(request.id.as_str()), request, project_id: project_id.clone(), version }
                }
            }
        }
        ShowDisconnect { on_change: move |()| version += 1 }
    }
}
