use dioxus::prelude::*;

use crate::api::answer_news::AnswerNews;
use crate::api::client::ApiError;
use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::api::post_way::PostWay;
use crate::api::yes_calls::AskedPost;
use crate::browser::load_page_again;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::use_price_turn;
use crate::views::create::PriceTurn;
use crate::views::create::ShowPriceButton;
use crate::views::publish::find_problem_page;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const CLAIM_LINE: &str = "The person who made it checks a line of this post first. \
    Then you can say yes";

async fn load_new_page() -> Result<(), Problem> {
    load_page_again().await;
    Ok(())
}

pub async fn save_answer(
    (way, old): (PostWay, AskedPost),
    answer: Result<Post, ApiError>,
    (on_news, on_done): (EventHandler<AnswerNews>, EventHandler<Post>),
) -> Result<(), Problem> {
    match way.find_news(&old, &answer).await? {
        Some(news) => on_news.call(news),
        None => on_done.call(answer?),
    }
    Ok(())
}

#[component]
pub fn ShowYesActions(
    row: AskedPost,
    on_change: EventHandler<Post>,
    on_news: EventHandler<AnswerNews>,
    on_ask: EventHandler<()>,
    on_given: EventHandler<Post>,
) -> Element {
    let attempt = use_attempt();
    let (post, way, is_own) = (row.post.clone(), use_post_way(), row.is_own);
    let is_stopped = way.is_link() && post.has_open_claim();
    let price = use_price_turn(&post, on_change);
    let save = move |()| {
        let (row, way) = (row.clone(), way.clone());
        attempt.start(async move {
            let answer = way.save_yes(&row.post).await;
            save_answer((way, row), answer, (on_news, on_given)).await
        });
    };
    let is_busy = attempt.is_running();
    rsx! {
        ShowActionBar {
            if is_stopped {
                p { class: "text-base leading-6 text-foreground", "{CLAIM_LINE}" }
            }
            ShowProblemBox { attempt }
            ShowProblemBox { attempt: price.attempt }
            ShowMainPart {
                div { class: if is_stopped { "grid" } else { "grid grid-cols-2 gap-3" },
                    ShowChangeButton { id: post.id.clone(), noun: post.get_noun(), is_own, is_busy, on_ask }
                    if !is_stopped {
                        ShowYesButton { post: post.clone(), price, is_busy, on_yes: save }
                    }
                }
            }
            if attempt.has_problem() {
                ShowPostAgain { id: post.id.clone(), attempt }
            }
        }
    }
}

#[component]
fn ShowChangeButton(
    id: String,
    noun: &'static str,
    is_own: bool,
    is_busy: bool,
    on_ask: EventHandler<()>,
) -> Element {
    rsx! {
        if is_own {
            Link { to: Route::PostPage { id }, class: SECOND, "Change this {noun}" }
        } else {
            button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_ask.call(()), "Ask for a change" }
        }
    }
}

#[component]
fn ShowYesButton(post: Post, price: PriceTurn, is_busy: bool, on_yes: EventHandler<()>) -> Element {
    rsx! {
        if post.has_open_claim() {
            Link { to: find_problem_page(&post), class: MAIN, "Check the words" }
        } else if post.is_price_old {
            ShowPriceButton { id: post.id, turn: price, class: MAIN }
        } else {
            button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| on_yes.call(()), "Say yes" }
        }
    }
}

#[component]
fn ShowPostAgain(id: String, attempt: Attempt) -> Element {
    let is_link = use_post_way().is_link();
    rsx! {
        if is_link {
            button { r#type: "button", class: SECOND, onclick: move |_| attempt.start(load_new_page()), "Read it again" }
        } else {
            Link { to: Route::PostPage { id }, class: SECOND, "Open the post" }
        }
    }
}
