use dioxus::prelude::*;

use crate::api::discord_calls::start_discord;
use crate::api::project_types::ProjectTemplate;
use crate::api::session::use_session;
use crate::api::word_store::save_words;
use crate::browser::open_address;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::desk::use_desk;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const FIRST_STEP: [&str; 2] = [
    "In Discord, hold the message",
    "In Discord, right-click the message",
];
const STEPS: [&str; 2] = ["Tap Apps, then \"Add to kilat\"", "Answer it from kilat"];
pub const PROJECT_KEY: &str = "discord-project";
const LINE: &str = "text-base leading-6 text-foreground/85";
const ROW: &str = "flex items-center gap-4";
const STEP: &str = "min-w-0 text-base font-medium leading-6 text-foreground";
const NUMBER: &str = "grid size-8 shrink-0 place-items-center rounded-full bg-foreground/10 \
    text-base font-semibold text-foreground";

#[component]
pub fn ShowDiscordLink(class: &'static str) -> Element {
    let desk = use_desk();
    let person = use_session().person();
    let is_open = person.is_some_and(|person| person.has_discord());
    let project = desk.get_project();
    if !is_open || project.template != ProjectTemplate::Sales {
        return rsx! {};
    }
    rsx! {
        Link { to: Route::ProjectRequests { id: project.id }, class, "Discord" }
    }
}

#[component]
pub fn ShowSteps() -> Element {
    rsx! {
        ol { class: "flex flex-col gap-5 rounded-2xl bg-card p-5",
            li { class: ROW,
                span { class: NUMBER, aria_hidden: true, "1" }
                span { class: STEP,
                    span { class: "lg:hidden", "{FIRST_STEP[0]}" }
                    span { class: "hidden lg:inline", "{FIRST_STEP[1]}" }
                }
            }
            for (place, step) in STEPS.into_iter().enumerate() {
                li { key: "{place}", class: ROW,
                    span { class: NUMBER, aria_hidden: true, "{place + 2}" }
                    span { class: STEP, "{step}" }
                }
            }
        }
    }
}

pub fn open_discord(attempt: Attempt, project_id: String) {
    attempt.start(async move {
        save_words(PROJECT_KEY, &project_id);
        open_address(&start_discord(&project_id).await?);
        Ok(())
    });
}

#[component]
pub fn ShowStart(project_id: String) -> Element {
    let attempt = use_attempt();
    let start = move |_| open_discord(attempt, project_id.clone());
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "Save requests from Discord" }
            p { class: LINE, "When a person asks for what you sell, save the message and answer it from here" }
        }
        ShowSteps {}
        div { class: "flex flex-col gap-3",
            ShowProblemBox { attempt }
            button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "Connect Discord" }
            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "kilat reads only the messages that you save. It sends nothing" }
        }
    }
}
