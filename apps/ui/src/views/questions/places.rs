use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::question_types::Question;
use crate::api::question_types::QuestionPlace;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::questions::card::ShowAnswerLink;

pub const TITLE: &str =
    "text-2xl font-bold leading-8 tracking-tight text-foreground [overflow-wrap:anywhere]";
const QUIET: &str = "text-base leading-6 text-muted-foreground";
const LINK: &str = "inline-flex min-h-11 items-center font-semibold text-foreground underline \
    underline-offset-4 hover:decoration-2";

#[component]
pub fn ShowQuestionPlaces(id: ReadSignal<String>) -> Element {
    let answer = use_api(move || {
        let path = format!("/questions/{id}");
        async move { fetch_json::<Question>(&path).await }
    });
    let list = ListQuery::default();
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Questions { list }, label: "Questions" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! { ShowOldQuestion {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(question)) => rsx! { ShowPlaceList { question } },
            }
        }
    }
}

#[component]
pub fn ShowOldQuestion() -> Element {
    rsx! {
        h1 { class: TITLE, "kilat does not have this question now" }
        p { class: QUIET, "We delete questions that nobody asked in the last 30 days" }
    }
}

#[component]
fn ShowPlaceList(question: Question) -> Element {
    let asks = question.format_asks();
    let own_answer = question.format_own_answer();
    let line = question.format_answer();
    let answer = question.answer.clone();
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{question.text}" }
            p { class: QUIET, "{asks}" }
        }
        ShowAnswerLink { question: question.clone(), own_answer, is_first: true }
        section { class: "flex flex-col gap-1",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "Where people ask it" }
            ul { class: "divide-y divide-border",
                for place in question.places {
                    ShowPlaceRow { key: "{place.link}", place }
                }
            }
        }
        section { class: "flex flex-col gap-1",
            h2 { class: "text-lg font-bold leading-7 text-foreground", "Who answers it" }
            p { class: QUIET, "{line}" }
            if let Some(answer) = answer {
                a { href: answer.link, target: "_blank", rel: "noopener noreferrer", class: "{LINK} self-start", "See the video" }
            }
        }
    }
}

#[component]
fn ShowPlaceRow(place: QuestionPlace) -> Element {
    let title = place.title.clone();
    rsx! {
        li { class: "flex flex-col gap-1 py-4",
            a { href: place.link, target: "_blank", rel: "noopener noreferrer", class: "text-base font-semibold leading-6 text-foreground hover:underline [overflow-wrap:anywhere]", "{title}" }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{place.channel}" }
            div { class: "flex flex-wrap gap-x-5",
                for (number, link) in (1..).zip(place.comments) {
                    a { key: "{link}", href: link, target: "_blank", rel: "noopener noreferrer", class: LINK, aria_label: "Comment {number} under {title}", "Comment {number}" }
                }
            }
        }
    }
}
