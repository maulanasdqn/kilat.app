use dioxus::prelude::*;

use crate::api::question_types::Question;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::questions::hide_button::ShowHideButton;

const MAIN: &str = "flex h-12 items-center justify-center rounded-lg bg-primary px-4 text-base \
    font-semibold text-primary-foreground hover:bg-primary/85";
const OUTLINE: &str = "flex h-12 items-center justify-center rounded-lg border \
    border-foreground/40 px-4 text-base font-semibold text-foreground hover:bg-muted";
const LINK: &str = "font-semibold text-foreground underline underline-offset-4 hover:decoration-2";

#[component]
pub fn ShowQuestionCard(question: Question, is_first: bool, version: Signal<u32>) -> Element {
    let own_answer = question.format_own_answer();
    let place = if own_answer.is_some() {
        "border border-border"
    } else {
        "bg-muted"
    };
    let asks = question.format_asks();
    let answer = question.format_answer();
    let (id, text) = (question.id.clone(), question.text.clone());
    rsx! {
        article { class: "flex flex-col gap-4 rounded-lg p-5 {place}",
            div { class: "flex flex-col gap-2",
                h3 { class: "text-lg font-bold leading-7 text-foreground [overflow-wrap:anywhere]", "{question.text}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground",
                    Link { to: Route::QuestionPlaces { id: id.clone() }, class: LINK, "{asks}" }
                    ". {answer}"
                }
            }
            div { class: "flex flex-col gap-1",
                ShowAnswerLink { question, own_answer, is_first }
                ShowHideButton { id, text, version }
            }
        }
    }
}

#[component]
pub fn ShowAnswerLink(question: Question, own_answer: Option<String>, is_first: bool) -> Element {
    let can_write = use_session().can_write();
    if let (Some(line), Some(post)) = (own_answer, question.post) {
        return rsx! {
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground",
                "{line}. "
                Link { to: Route::PostPage { id: post.id }, class: LINK, "See your post" }
            }
        };
    }
    if !can_write {
        return rsx! {};
    }
    let class = if is_first { MAIN } else { OUTLINE };
    let label = format!("Answer it in a post: {}", question.text);
    rsx! {
        Link { to: Route::AnswerPost { id: question.id, kind: String::new() }, class, aria_label: label, "Answer it in a post" }
    }
}
