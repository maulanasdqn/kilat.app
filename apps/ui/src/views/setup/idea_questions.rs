use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::question_types::QuestionList;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::wait_for_millis;
use crate::views::home_search::found_all::ShowFoundQuestions;

const PAUSE_MILLIS: u32 = 10_000;

#[component]
pub fn ShowIdeaQuestions(is_short: bool) -> Element {
    let person = use_session().person();
    if !is_short || !person.is_some_and(|person| person.has_questions()) {
        return rsx! {};
    }
    rsx! { ShowBuyerQuestions {} }
}

#[component]
fn ShowBuyerQuestions() -> Element {
    let mut version = use_signal(|| 0);
    let answer = use_api(move || {
        version();
        fetch_json::<QuestionList>("/questions")
    });
    use_future(move || async move {
        loop {
            wait_for_millis(PAUSE_MILLIS).await;
            let is_looking = matches!(&*answer.peek(), Some(Ok(list)) if list.is_looking);
            if is_looking {
                version += 1;
            }
        }
    });
    let found = answer.read().clone();
    let Some(Ok(list)) = found else {
        return rsx! {};
    };
    if list.items.is_empty() {
        return rsx! {
            if list.is_looking {
                p { role: "status", class: "text-base leading-6 text-muted-foreground", "We also read what buyers ask" }
            }
        };
    }
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "Buyers ask this" }
            ShowFoundQuestions { questions: list.items }
        }
    }
}
