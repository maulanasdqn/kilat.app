use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::post_way::load_link_posts;
use crate::api::post_way::LinkPosts;
use crate::api::post_way::PostWay;
use crate::api::session::use_api;
use crate::api::yes_calls::AskedPost;
use crate::browser::load_page_again;
use crate::clock::load_clock;
use crate::views::account::attempt::use_attempt;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::yes::link_end::ShowLinkEnd;
use crate::views::yes::page::AskedStep;
use crate::views::yes::page::AskedTurn;
use crate::views::yes::past::use_past_step;
use crate::views::yes::past::ShowPastAnswer;
use crate::views::yes::reader::show_title;
use crate::views::yes::reader::ShowAskedPost;
use crate::views::yes::reader::ShowOpenBrand;
use crate::views::yes::words::format_again;
use crate::views::yes::words::format_asked_end;

const LINE: &str = "text-base leading-6 text-muted-foreground";

async fn load_posts(code: String) -> Result<LinkPosts, ApiError> {
    load_clock().await;
    load_link_posts(code).await
}

fn move_first(mut posts: Vec<AskedPost>, wanted: &str) -> Vec<AskedPost> {
    posts.sort_by_key(|row| row.post.id != wanted);
    posts
}

#[component]
pub fn ShowYesLink(code: ReadSignal<String>, post: String) -> Element {
    let answer = use_api(move || load_posts(code()));
    let found = answer.read().clone();
    rsx! {
        document::Title { "Can this go out? | kilat" }
        main { class: "mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-5 px-5 pt-6",
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: TITLE, "This link does not work any more" }
                    p { class: LINE, "Open the last email about a post, or ask the person who sent it" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(found)) => rsx! {
                    ShowLinkTurn { way: PostWay { code: Some(code()), brand_name: found.brand_name }, posts: move_first(found.posts, &post) }
                },
            }
        }
    }
}

fn open_next(mut is_done: Signal<bool>) {
    is_done.set(false);
    show_title();
}

#[component]
fn ShowLinkTurn(way: PostWay, posts: Vec<AskedPost>) -> Element {
    use_context_provider(|| way.clone());
    let mut turn = use_signal(AskedTurn::default);
    let mut is_done = use_signal(|| false);
    let attempt = use_attempt();
    let count = posts.len();
    let shown = turn.read().find_open(posts);
    let on_step = use_callback(move |(row, step): (AskedPost, AskedStep)| {
        turn.write().add_step(row, step);
        is_done.set(step != AskedStep::Later);
        show_title();
    });
    let on_undo = use_callback(move |id: String| {
        let way = way.clone();
        attempt.start(async move {
            way.delete_yes(&id).await?;
            turn.write().delete_last(&id);
            open_next(is_done);
            Ok(())
        });
    });
    let on_past = use_past_step(turn);
    if let Some((past, left)) = turn.read().find_past(count) {
        return rsx! { ShowPastAnswer { past, left, turn } };
    }
    let last = turn.read().last.clone().filter(|_| is_done());
    if let Some(last) = last {
        let left = count - turn.read().seen.len();
        return rsx! { ShowLinkEnd { last, left, attempt, on_undo, on_next: move |()| open_next(is_done) } };
    }
    let Some(row) = shown else {
        return rsx! { ShowReadPosts { turn } };
    };
    let place = format!("Post {} of {count}", turn.read().seen.len() + 1);
    rsx! {
        for row in [row] {
            ShowAskedPost { key: "{row.post.id}", row, place: place.clone(), on_step, on_past }
        }
    }
}

#[component]
fn ShowReadPosts(turn: Signal<AskedTurn>) -> Element {
    let AskedTurn { later, seen, .. } = turn();
    let title = if seen.is_empty() {
        format_asked_end(0, 0)
    } else {
        "You read all posts"
    };
    rsx! {
        ShowOpenBrand {}
        h1 { tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
        p { class: LINE, "You can close this page. We email you when a new post waits" }
        if later > 0 {
            button { r#type: "button", class: SECOND, onclick: move |_| async move { load_page_again().await }, "{format_again(later)}" }
        }
    }
}
