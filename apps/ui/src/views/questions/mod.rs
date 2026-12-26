mod ask_own;
mod card;
mod hide_button;
mod home;
mod look_card;
mod look_row;
mod no_answer;
mod no_questions;
mod own_words;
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
use crate::views::questions::ask_own::QuestionControls;
use crate::views::questions::ask_own::ShowAskOwn;
use crate::views::questions::card::ShowQuestionCard;
use crate::views::questions::hide_button::LIST_TITLE;
use crate::views::questions::look_card::ShowLookCard;
use crate::views::questions::look_row::LookRow;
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
    let version = use_signal(|| 0);
    let text = use_signal(String::new);
    use_resource(move || {
        version();
        load_questions(answer, (controls.search)())
    });
    let search = controls.search;
    let found = answer.read().clone();
    rsx! {
        ShowDiscoverHeader { controls, placeholder: "Search the questions", is_loading: false }
        match found {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorText { error } },
            Some(Ok(list)) => rsx! { ShowQuestionList { list, controls: QuestionControls { search, version, text } } },
        }
    }
}

#[component]
fn ShowQuestionList(list: QuestionList, controls: QuestionControls) -> Element {
    let search = (controls.search)();
    let is_first_look = list.is_first_look() && search.trim().is_empty();
    let running = list.find_own(&search).filter(|look| look.is_running());
    let rows = match running {
        Some(look) => vec![LookRow::build_running(&look.text)],
        None if is_first_look => list.list_look_rows(),
        None => Vec::new(),
    };
    let is_looking = !rows.is_empty();
    let (credits, own) = (list.look_credits, list.own.clone());
    let can_ask = !list.topics.is_empty() && !is_looking;
    rsx! {
        if is_looking {
            ShowLookCard { rows }
        }
        if !list.items.is_empty() {
            ShowFoundQuestions { list, is_looking, version: controls.version }
        } else if !is_looking {
            ShowNoQuestions { list, controls }
        }
        if can_ask {
            ShowAskOwn { controls, credits, own }
        }
    }
}

#[component]
fn ShowFoundQuestions(list: QuestionList, is_looking: bool, version: Signal<u32>) -> Element {
    let first_open = list
        .items
        .iter()
        .position(|question| question.post.is_none());
    let source = list.format_source_line();
    rsx! {
        section { class: "flex flex-col gap-4",
            div { class: "flex flex-col gap-1",
                h2 { id: LIST_TITLE, tabindex: "-1", class: "text-lg font-bold leading-7 text-foreground outline-none", "What buyers ask right now" }
                p { class: QUIET, "{source}" }
                if !is_looking {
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
                        ShowQuestionCard { question, is_first: first_open == Some(place), version }
                    }
                }
            }
        }
    }
}
