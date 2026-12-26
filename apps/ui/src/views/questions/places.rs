use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::public_settings::use_public_settings;
use crate::api::question_types::Question;
use crate::api::question_types::QuestionPlace;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::views::create::answer_post::ARTICLE;
use crate::views::create::article::format_article_label;
use crate::views::create::use_allowance;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::SECOND;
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
    let places = question.places.clone();
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{question.text}" }
            p { class: QUIET, "{asks}. {line}" }
            if let Some(answer) = answer {
                a { href: answer.link, target: "_blank", rel: "noopener noreferrer", class: "{LINK} self-start", "See their video" }
            }
        }
        section { class: "short:order-last", aria_label: "Where people ask it",
            ul { class: "divide-y divide-border border-y border-border",
                for place in places {
                    ShowPlaceRow { key: "{place.link}", place }
                }
            }
        }
        ShowActionBar {
            ShowAnswerLink { question: question.clone(), own_answer, is_first: true }
            ShowArticleLink { question }
        }
    }
}

#[component]
fn ShowArticleLink(question: Question) -> Element {
    let allowance = use_allowance();
    let has_articles = allowance.as_ref().is_some_and(|found| found.has_articles);
    let can_write = use_session().can_write() && use_public_settings().is_writer_open;
    if !has_articles || !can_write || question.post.is_some() {
        return rsx! {};
    }
    let label = format_article_label("Write an article", allowance.as_ref());
    let to = Route::AnswerPost {
        id: question.id,
        kind: ARTICLE.to_string(),
    };
    rsx! { Link { to, class: SECOND, "{label}" } }
}

#[component]
fn ShowPlaceRow(place: QuestionPlace) -> Element {
    let count = place.format_count();
    let title = place.title.clone();
    let link = place.comments.first().cloned().unwrap_or(place.link);
    rsx! {
        li { class: "flex flex-col gap-1 py-4",
            div { class: "flex items-start justify-between gap-4",
                h2 { class: "min-w-0 text-base font-semibold leading-6 text-foreground [overflow-wrap:anywhere]", "{title}" }
                p { class: "shrink-0 text-base font-semibold leading-6 text-foreground", "{count}" }
            }
            if let Some(quote) = place.quote {
                p { class: "text-[0.9375rem] leading-6 text-foreground/85 [overflow-wrap:anywhere]", "\u{201c}{quote}\u{201d}" }
            }
            a { href: link, target: "_blank", rel: "noopener noreferrer", class: "{LINK} self-start", aria_label: "See it on YouTube: {title}", "See it on YouTube" }
        }
    }
}
