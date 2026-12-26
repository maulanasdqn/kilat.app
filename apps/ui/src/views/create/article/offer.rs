use dioxus::prelude::*;

use crate::api::article_types::create_article_copy;
use crate::api::article_types::find_article_copy;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::carousel::find_article_stop;
use crate::views::carousel::CardStop;
use crate::views::carousel::LINE;
use crate::views::create::article::article_words::can_offer_article;
use crate::views::create::article::article_words::format_article_label;
use crate::views::create::use_allowance;

fn use_article_tap(attempt: Attempt, id: String) -> Callback<bool> {
    let pages = navigator();
    use_callback(move |is_stopped: bool| {
        let id = id.clone();
        if is_stopped {
            pages.push(Route::EmptyCredits { posts: 0, post: id });
            return;
        }
        attempt.start(async move {
            let copy = create_article_copy(&id).await?;
            pages.push(Route::PostPage { id: copy.id });
            Ok(())
        });
    })
}

#[component]
pub fn ShowArticleOffer(post: Post) -> Element {
    let allowance = use_allowance();
    if !can_offer_article(&post, allowance.as_ref()) {
        return rsx! {};
    }
    rsx! { ShowArticleButton { id: post.id } }
}

#[component]
fn ShowArticleButton(id: String) -> Element {
    let attempt = use_attempt();
    let allowance = use_allowance();
    let is_owner = use_session().can_choose_plan();
    let source = id.clone();
    let copy = use_api(move || {
        let id = source.clone();
        async move { find_article_copy(&id).await }
    });
    let on_tap = use_article_tap(attempt, id);
    let Some(copy) = copy.read().as_ref().map(|copy| matches!(copy, Ok(Some(_)))) else {
        return rsx! {};
    };
    let stop = find_article_stop(allowance.as_ref(), is_owner);
    let is_stopped = !copy && stop == Some(CardStop::Credits);
    let label = if copy {
        "Open the article of this idea".to_string()
    } else {
        format_article_label("Write an article", allowance.as_ref())
    };
    rsx! {
        div { class: "flex flex-col gap-3",
            ShowProblemBox { attempt }
            button { r#type: "button", class: LINE, disabled: attempt.is_running(), onclick: move |_| on_tap.call(is_stopped), "{label}" }
        }
    }
}
