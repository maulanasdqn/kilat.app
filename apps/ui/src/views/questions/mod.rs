mod card;
mod home;
mod look_card;
mod no_questions;
pub mod places;
mod words;

pub use home::ShowHomeQuestions;

use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::question_types::QuestionList;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::views::discover::ShowDiscoverHeader;
use crate::views::list_address::use_address_controls;
use crate::views::list_address::ListStart;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::paged_list::encode_query_value;
use crate::views::questions::card::ShowQuestionCard;
use crate::views::questions::look_card::ShowLookCard;
use crate::views::questions::no_questions::ShowNoQuestions;

const TYPE_MILLIS: u32 = 300;
const LOOK_MILLIS: u32 = 4_000;
const QUIET: &str = "text-[0.9375rem] leading-6 text-muted-foreground";

type Answer = Option<Result<QuestionList, ApiError>>;

async fn load_questions(mut answer: Signal<Answer>, search: String) {
    let path = format!("/questions?search={}", encode_query_value(search.trim()));
    if answer.peek().is_some() {
        wait_for_millis(TYPE_MILLIS).await;
    }
    loop {
        let found = fetch_json::<QuestionList>(&path).await;
        let is_looking = found.as_ref().is_ok_and(|list| list.is_looking);
        answer.set(Some(found));
        if !is_looking {
            return;
        }
        wait_for_millis(LOOK_MILLIS).await;
    }
}

#[component]
pub fn ShowQuestions(list: ListQuery) -> Element {
    let controls = use_address_controls(
        &list,
        ListStart {
            view: "",
            extra: "",
            build_route: |list| Route::Questions { list },
        },
    );
    let answer: Signal<Answer> = use_signal(|| None);
    use_resource(move || load_questions(answer, (controls.search)()));
    let found = answer.read().clone();
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search the questions", is_loading: false }
        match found {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error } },
            Some(Ok(list)) => rsx! { ShowQuestionList { list, search: controls.search } },
        }
    }
}

#[component]
fn ShowQuestionList(list: QuestionList, search: Signal<String>) -> Element {
    let is_first_look = list.is_first_look() && search().trim().is_empty();
    let is_empty = list.items.is_empty();
    rsx! {
        if is_first_look {
            ShowLookCard { list: list.clone() }
        }
        if !is_empty {
            ShowFoundQuestions { list, is_first_look }
        } else if !is_first_look {
            ShowNoQuestions { list, search }
        }
    }
}

#[component]
fn ShowFoundQuestions(list: QuestionList, is_first_look: bool) -> Element {
    let first_open = list
        .items
        .iter()
        .position(|question| question.post.is_none());
    let source = list.format_source_line();
    rsx! {
        section { class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-bold leading-7 text-foreground", "What buyers ask right now" }
                p { class: QUIET, "{source}" }
                if !is_first_look {
                    if let Some(note) = list.find_old_note() {
                        p { class: QUIET, "{note}" }
                    }
                    if list.is_looking {
                        p { role: "status", class: QUIET, "We look for more questions now" }
                    }
                }
            }
            ul { class: "grid items-start gap-4 lg:grid-cols-2",
                for (place, question) in list.items.into_iter().enumerate() {
                    li { key: "{question.id}",
                        ShowQuestionCard { question, is_first: first_open == Some(place) }
                    }
                }
            }
        }
    }
}
