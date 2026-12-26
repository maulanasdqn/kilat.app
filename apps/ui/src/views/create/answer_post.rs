use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_types::PostRequest;
use crate::api::question_types::Question;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::MAIN_PART;
use crate::views::create::product::use_fit_products;
use crate::views::create::product::ShowProductChoice;
use crate::views::create::start::use_allowance;
use crate::views::create::start::use_idea_reader;
use crate::views::create::start::use_post_start;
use crate::views::create::start::ShowIdeaField;
use crate::views::create::start::ShowWriteButton;
use crate::views::create::write_stop::ShowWriteStop;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::find_owner_stop;
use crate::views::questions::places::ShowOldQuestion;
use crate::views::questions::places::TITLE;

pub const ARTICLE: &str = "article";
const HELP: &str = "You can leave it empty. Then kilat uses only what your shop says";

#[component]
pub fn ShowAnswerPost(id: ReadSignal<String>, kind: String) -> Element {
    let is_article = kind == ARTICLE;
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
                Some(Ok(question)) => rsx! { ShowAnswerForm { key: "{question.id}{is_article}", question, is_article } },
            }
        }
    }
}

fn get_page_name(is_article: bool) -> &'static str {
    if is_article {
        "Answer a question in an article"
    } else {
        "Answer a question"
    }
}

#[component]
fn ShowAnswerForm(question: Question, is_article: bool) -> Element {
    let question_id = question.id.clone();
    let draft = use_signal(|| PostRequest {
        question_id: Some(question_id),
        is_article,
        ..PostRequest::default()
    });
    let subject = format!("{} {}", question.word, question.text);
    let own = use_fit_products((None, subject), draft);
    let (attempt, start) = use_post_start(draft, own);
    let on_read = use_idea_reader(draft, own);
    let allowance = use_allowance();
    let is_owner = use_session().can_choose_plan();
    let has_bar = find_owner_stop(allowance.as_ref(), is_owner).is_none();
    let asks = question.format_asks();
    rsx! {
        div { class: "flex flex-col gap-1",
            p { class: "text-base leading-6 text-muted-foreground", {get_page_name(is_article)} }
            h1 { class: TITLE, "{question.text}" }
            p { class: "text-base leading-6 text-muted-foreground", "{asks}" }
        }
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            ShowWriteStop { allowance: allowance.clone() }
            ShowIdeaField { draft, own, help: HELP, label: "What is your answer?" }
            match own() {
                None => rsx! { ShowLoadingRows {} },
                Some(own) => rsx! { ShowProductChoice { own, draft } },
            }
            if has_bar {
                ShowActionBar {
                    ShowWriteButton { attempt, allowance, on_read, is_article, main_class: MAIN_PART }
                }
            } else {
                ShowWriteButton { attempt, allowance, on_read, is_article }
            }
        }
    }
}
