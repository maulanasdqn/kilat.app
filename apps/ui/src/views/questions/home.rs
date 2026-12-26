use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::question_types::WaitingQuestions;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::questions::words::format_waiting_questions;

#[component]
pub fn ShowHomeQuestions() -> Element {
    let person = use_session().person();
    if !person.is_some_and(|person| person.has_questions()) {
        return rsx! {};
    }
    rsx! { ShowWaitingQuestions {} }
}

#[component]
fn ShowWaitingQuestions() -> Element {
    let answer = use_api(|| fetch_json::<WaitingQuestions>("/questions/waiting"));
    let count = match &*answer.read() {
        Some(Ok(waiting)) => waiting.count,
        _ => 0,
    };
    if count == 0 {
        return rsx! {};
    }
    let title = format_waiting_questions(count);
    let list = ListQuery::default();
    rsx! {
        section { class: "mt-4 flex flex-wrap items-center justify-between gap-x-4 gap-y-3 rounded-lg bg-muted p-4",
            h2 { class: "min-w-40 flex-1 text-base font-semibold leading-6 text-foreground", "{title}" }
            Link { to: Route::Questions { list }, class: "flex h-12 items-center justify-center rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-background", "See them" }
        }
    }
}
